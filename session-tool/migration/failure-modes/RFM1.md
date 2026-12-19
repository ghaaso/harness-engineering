# RFM1: failure modes of Rust development (people and AI coding agents)

Collected 2026-11-24 by helper RFM1 (sonnet). "Read" means fetched whole with curl and searched as text; "search summary" means only a search tool's short summary was seen. All dates read are 2026-11-24.
Levels: 1 = Tauri program, 2 = Rust to WebAssembly picture logic, 3 = short-lived command-line programs, all = every level.
Ranked by cost to this build (a rebuild or a wrong result costs most). Every Clippy lint name below was found in the Clippy changelog (https://raw.githubusercontent.com/rust-lang/rust-clippy/master/CHANGELOG.md, read). I did not check each lint's group; the restriction lints are off by default, so a hook must enable them by name.

## What the published studies say

- Errors in LLM-written code, six models, 1,651 contest problems (arXiv 2608.00661, https://arxiv.org/html/2608.00661, HTML read in full as text). "23,416 [samples failed to compile] in Rust" against 9,953 in C++, 6,996 in Java and 12,304 in C. Rust compile errors: "16.7% of errors related to 'Ownership and lifetime' and 6.1% to 'Trait/type bound'"; "Incompatible parameter types" 43.4%; "Missing import" 20.5%. Runtime: 11,038 Rust samples; "Numeric-overflow errors appear mostly in Rust (43.9%)", "Incorrect input processing" 22.4%, out-of-bound 28.2%. Limits: small contest programs, four small open models and two mid-size proprietary ones, no async, no Windows, no multi-file crates, nothing on Sonnet or Opus.
- RustAssistant (Microsoft, arXiv 2308.05177, abstract read at https://arxiv.org/abs/2308.05177): "peak accuracy of roughly 74% on real-world compilation errors in popular open-source Rust repositories". About one in four compile errors was not fixed by its best loop; 2023 models.
- Crate hallucination (arXiv 2606.08444, abstract read at https://arxiv.org/abs/2606.08444): "different models exhibit surprisingly consistent hallucination rates, and these rates show minimal sensitivity to model parameters". The rates themselves I did not read.
- Not found: a published study of Sonnet or Opus class agents on multi-crate Rust; of how often an agent masks a borrow error with clone or Arc<Mutex> (the search returned "no source on the clone/Arc/Mutex workaround"); of Windows-specific failures. Rows resting on practice or on one source say so.

## Ranked entries

### RFM1-01 Panics from unwrap, expect, indexing and arithmetic in code that must not die
Goes wrong: a value assumed present or in range is not; the thread panics; a long-running watcher dies, or a per-tool-call program fails the agent's tool call.
Cost: the Cloudflare outage of 2025-11-18 involved `Result::unwrap()` on an `Err` in a Rust proxy: "thread fl2_worker_thread panicked: called Result::unwrap() on an Err value" (from a search summary of third-party write-ups and Simon Willison's quote; Cloudflare's own page is script-rendered and I could not read it; self-reported by Cloudflare; https://blog.cloudflare.com/18-november-2025-outage/). In the LLM study, runtime errors are mostly out-of-bound, input-processing and overflow panics (arXiv 2608.00661).
Level: all (3 worst).
Avoided: no `unwrap`, `expect`, `[i]` or `as` casts on data from files, JSON or the window; return `Result`; use `get()`, `checked_*`, `try_from`; one top-level `main` turns any error into a defined exit code and a logged line.
Caught: Clippy `unwrap_used`, `expect_used`, `panic`, `indexing_slicing`, `arithmetic_side_effects`, `cast_possible_truncation`, `string_slice`, `todo`, `unimplemented`, `dbg_macro`, set in the workspace `[lints.clippy]` table (Cargo manifest reference documents `[lints]`: https://doc.rust-lang.org/cargo/reference/manifest.html) and run as `cargo clippy --all-targets -- -D warnings`; the hook greps the diff for `.unwrap()` outside `#[cfg(test)]`; a panic hook writes the message to the log file.

### RFM1-02 Release builds drop overflow checks, so tested and shipped behaviour differ
Goes wrong: arithmetic that panics in a debug test run wraps silently in release, so what was tested is not what ships.
Cost: Rust book, read: in release mode "Rust performs two's complement wrapping" (https://doc.rust-lang.org/book/ch03-02-data-types.html). The Rust Performance Book says release builds "omit debug assertions and integer overflow checks" (https://raw.githubusercontent.com/nnethercote/perf-book/master/src/build-configuration.md, read). Overflow was 43.9% of Rust runtime errors in the LLM study.
Level: all (2 and 3 most).
Avoided: `checked_`, `saturating_`, `wrapping_` explicitly for data-derived numbers; run the parity tests on the release binary too.
Caught: `arithmetic_side_effects`; consider `overflow-checks = true` in `[profile.release]` and measure its cost; the hook runs `cargo test --release` as well as the debug run.

### RFM1-03 Borrow-checker and lifetime detours: agent loops, then hides the error
Goes wrong: an agent meets an ownership error, patches around it, loops, and ends with `.clone()` everywhere, `Rc/Arc<Mutex<..>>` around state, `'static` bounds or `Box::leak`: it compiles but costs speed and invites deadlock.
Cost: ownership and lifetime errors are 16.7% of Rust compile errors in the LLM study. One Hacker News commenter says LLMs loop on borrow errors and reach for Rc/Arc (one comment, from a search summary of https://hn.nuxt.dev/item/43851143, not read). The best repair loop reached about 74% (arXiv 2308.05177).
Level: all.
Avoided: owned values passed by move, ids or indices instead of references between structures (the picture's nodes and lines fit this); one owner of state behind a channel rather than shared locks; a cap on fix attempts per error (for example 3) after which the agent stops and reports.
Caught: Clippy `redundant_clone`, `clone_on_ref_ptr`, `needless_pass_by_value`, `mutex_atomic`; the hook counts `.clone()`, `Arc<Mutex`, `Rc<RefCell` and `'static` in the diff against a per-file baseline and flags growth; the hook counts consecutive failed `cargo check` runs with the same error code in the session log and stops at the cap.

### RFM1-04 A lock held across `.await`; blocking calls inside async code
Goes wrong: a `std::sync::Mutex` guard held over an `.await` deadlocks or makes the future non-`Send`; a blocking call (file read, sleep, heavy loop) in an async task starves the runtime, so the live feed and window stall.
Cost: Qovery (one company's blog, own experience, read in part, https://qovery.com/blog/common-mistakes-with-rust-async): holding a lock across an await "will lead you with assurance to a deadlock"; the same post says a plain `std::sync::Mutex` is right when the guard is not held across an await, and the async mutex is "less performant". Tokio's tutorial (read in part, https://tokio.rs/tokio/tutorial/shared-state): `std::sync::MutexGuard` "is not `Send`". Tokio docs: `spawn_blocking` "Runs the provided closure on a thread where blocking is acceptable" (https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html).
Level: 1 (server, watcher, feed).
Avoided: keep level 3 programs fully synchronous, with no async runtime; at level 1 keep critical sections short, never await while holding a guard, put file reads in `spawn_blocking` or a dedicated thread.
Caught: Clippy `await_holding_lock`, `await_holding_refcell_ref` (deny), `large_futures`, `unused_async`; a test that blocks one worker thread for a set time and checks the feed still answers (measurement: feed latency under load; the limit is set from a baseline).

### RFM1-05 Task cancellation: code after an `.await` or inside `select!` may never run
Goes wrong: a future can be dropped at any await point, so cleanup, counters, partial writes and buffered messages are skipped; a refactor to `select!` introduces it silently.
Cost: Qovery, read in part: "async task in Rust have no guarantee to be run until completion. They can be cancelled, or stopped being polled, at any await point"; some futures are not cancel-safe: "Dropping it, means that your application will lose the buffered message". One blog.
Level: 1.
Avoided: cleanup in `Drop` guards; no stateful line reader in a `select!` branch unless cancel-safe; the file-tail reader lives in its own task that owns its buffer.
Caught: no lint catches it fully. Partial: a test that cancels the tail task mid-read and checks no line is lost or doubled; the hook greps for `select!` and requires a comment "cancel-safe:" per branch.

### RFM1-06 File watching on Windows: duplicate, missing and renamed events
Goes wrong: one save yields several events; editors that write a temp file and rename give create/rename sequences; directory renames can give nothing; very many files can drop events; an appended log line may be seen half written.
Cost: the `notify` crate's own docs, read (https://raw.githubusercontent.com/notify-rs/notify/main/notify/src/lib.rs): editor behaviour "can differ a lot between file editors. Some truncate the file on save, some create a new one and replace the old one"; "Windows may emit no event for a directory rename or move"; "When watching a very large amount of files, notify may fail to receive all events". The Windows backend is ReadDirectoryChangesW (search summary).
Level: 1.
Avoided: treat events as hints only: on any event re-stat the file and read from the stored byte offset; watch the directory, not the file; detect truncation (size below offset) and replacement; add a slow periodic rescan; read only up to the last newline and keep the tail for the next read.
Caught: a test that appends in tiny pieces, truncates, replaces by rename and deletes, with events dropped on purpose, and checks the store equals a full reread (pass or fail); the hook refuses a watcher with no rescan timer (grep for the rescan constant).

### RFM1-07 JSON-lines edge cases in serde_json
Goes wrong: integers above 2^53 or long decimals lose precision; a half-written last line fails a whole-file parse; a byte-order mark, CRLF or a non-UTF-8 byte breaks a line; unknown or missing fields behave differently depending on derive attributes; key order changes.
Cost: serde_json's own Cargo comments, read (https://raw.githubusercontent.com/serde-rs/json/master/Cargo.toml): `float_roundtrip` makes "f64 -> JSON -> f64 produce output identical to the input" at "approximately 2x performance cost for parsing floats"; `arbitrary_precision` is needed for JSON -> Number -> JSON to be identical; `preserve_order` keeps key order. Rust std docs (read in part): reading bytes that are not valid UTF-8 returns an error (https://doc.rust-lang.org/std/io/struct.Stdin.html). JavaScript holds every number as a double, so ids above 2^53 already differ there.
Level: all.
Avoided: parse a line at a time, skip and count bad lines, never abort the file; read bytes, strip BOM and `\r`, decode lossily and count replacements; decide per type whether unknown fields are errors (`deny_unknown_fields`) and write it down; use `preserve_order` where output depends on key order.
Caught: a fixture of real log lines plus hostile ones (truncated, BOM, CRLF, large integer, deep nesting, duplicate keys) parsed by Rust and by the old JavaScript, outputs compared line by line; the count of bad lines must equal a recorded number.

### RFM1-08 Windows toolchain: MSVC build tools, linker, long paths
Goes wrong: the MSVC target needs the Visual Studio C++ build tools and Windows SDK; a missing or half-installed set gives linker errors (`link.exe` not found, or the wrong `link.exe`) that an agent tries to fix by editing code; paths over 260 characters fail in tools not long-path aware.
Cost: rustup book, read (https://rust-lang.github.io/rustup/installation/windows-msvc.html): "To compile programs into an exe file, Rust requires a linker, libraries and Windows API import libraries. For msvc targets these can be acquired through Visual Studio"; rustup-init "will offer to automatically install the prerequisites" (an install: the owner's word first, CLAUDE.md rule 3). Long-path trouble on this machine is already recorded in the owner's notes.
Level: all.
Avoided: one preflight, once per machine, not per agent: `rustc -vV`, `cargo -V`, `where link.exe`, and a timed hello-world build; an agent that sees a linker error reports it and does not edit source; keep the workspace path short.
Caught: the hook runs the preflight and caches the result in a file; a compile error matching `LNK\d{4}` or "linker `link.exe` not found" is classed "toolchain" and routed to the owner, not to the builder.

### RFM1-09 Antivirus and locked files on Windows (os error 5, "failed to link or copy")
Goes wrong: Defender or another scanner, or a running copy of the program, holds a freshly built `.exe`; Cargo fails with "Access is denied (os error 5)"; the installer cannot overwrite a running program; every process start is scanned, which slows tests.
Cost: forum and issue reports (search summary, not read: https://github.com/rust-lang/cargo/issues/2306, https://users.rust-lang.org/t/cargo-failed-to-link-or-copy/13729): disabling the antivirus processes made Cargo work; one case traced to `build-script-build.exe`; a workaround was moving the target directory elsewhere. nextest docs, read (https://nexte.st/docs/installation/windows/): "Your antivirus software ... might interfere with process execution, making your test runs significantly slower", and "process creation is significantly slower on Windows than it is on Unix platforms".
Level: all.
Avoided: keep `target/` outside synced or scanned folders and outside the repository (`CARGO_TARGET_DIR`); stop the running program before replacing it; retry a failed link once after a delay, then report; no Defender exclusions without the owner's word.
Caught: the hook greps cargo output for `os error 5`, `os error 32`, `failed to link or copy`, "Access is denied", records them as "locked file" and lists the process holding it; a start-time measurement as in RFM1-12.

### RFM1-10 Hallucinated crates, versions and APIs
Goes wrong: an agent names a crate that does not exist or is a lookalike, a version that does not exist, or an API removed or changed in a later major version.
Cost: arXiv 2606.08444 (abstract read): crate hallucination is real and consistent across models. Search summary only: a review found hallucinated crate versions even in capable agents, and a call to a `tokio::sync::mpsc` API said to not exist since 2023 (unverified).
Level: all.
Avoided: add dependencies only from a list the plan approves; take versions from `cargo add` or the registry, not memory; read the docs.rs page of the pinned version before calling an API.
Caught: the hook diffs `Cargo.toml` and `Cargo.lock` against an allowlist file and fails on any unlisted crate; `cargo deny check` with `[bans]` and `[sources]` (cargo-deny, "Cargo plugin for linting your dependencies": https://github.com/EmbarkStudios/cargo-deny, README top read); `cargo metadata --locked` must succeed.

### RFM1-11 Dependency bloat: compile time, binary size and start-up of the command-line programs
Goes wrong: one convenience crate (async runtime, argument parser with many features, regex, TLS) pulls in hundreds of crates; builds slow, binaries grow, level 3 start-up grows.
Cost: not quantified in a source I read. min-sized-rust (read, https://raw.githubusercontent.com/johnthagen/min-sized-rust/main/README.md) lists the levers `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`, and says "Debug binaries can be 30% or more larger than release binaries". Our figures must be measured.
Level: 3 first, then 1 and 2 (WebAssembly size).
Avoided: level 3 programs get a dependency budget (for example std, `serde_json`, at most one argument parser); `default-features = false`; no async runtime in level 3.
Caught: the hook runs `cargo tree --edges normal --prefix none | sort -u | wc -l` and fails above a budget set per program; release exe size in bytes against a stored baseline (limit set from the first measurement); `cargo build --timings` saved per build (named in https://nnethercote.github.io/perf-book/compile-times.html).

### RFM1-12 Start-up time of short-lived programs measured the wrong way
Goes wrong: the program is timed inside `main`, looks fast, but the whole process (load, scan, console set-up) is far slower; effort goes into code that is a small part of the cost.
Cost: a Rust forum post (search summary, not read: https://users.rust-lang.org/t/what-is-a-proper-way-to-measure-time-execution/91680) reports `Measure-Command` at 798 ms against about 40 ms from an in-program timer (one person, one machine). One blog (search summary, not read) reports an empty `main` spawns as fast as the real program. nextest (read): process creation is slower on Windows.
Level: 3.
Avoided: time the whole process from outside, many runs, report median and 95th percentile; first measure an empty-`main` program on this machine as the floor.
Caught: a script runs each program 30 times from a clean shell with stub input and records median and p95 milliseconds in a file; the hook fails when p95 exceeds a recorded budget or exceeds the Node script it replaces, measured on this machine. No figure comes from a source; it must be measured.

### RFM1-13 Windows paths: verbatim prefix, case, separators, reserved names
Goes wrong: `canonicalize` returns `\\?\C:\...` paths that do not equal the paths the picture, the logs or other programs use; Rust compares paths case-sensitively while NTFS does not; slashes mix in JSON; names like `CON` or `NUL`, and trailing dots or spaces, are legal elsewhere and not on Windows.
Cost: std docs, read (https://doc.rust-lang.org/std/fs/fn.canonicalize.html): "On Windows, this converts the path to use extended length path [syntax]". Cost to this build not measured.
Level: 1 and 3.
Avoided: normalise once at the boundary into one internal form (forward slashes, no verbatim prefix, case-folded lookup key) and keep the original for display; do not use `canonicalize` for keys; never build paths by string concatenation.
Caught: unit tests with a table of real path pairs (drive-letter case, `\\?\`, mixed slashes, spaces, non-ASCII, over 260 characters) that must map to one key; the hook greps for `canonicalize(` and `format!("{}/{}"` in path code.

### RFM1-14 Locked and replaced files: reading while another program appends; renaming over open files
Goes wrong: rename over an existing file, delete of a file another process has open, or reading a log while a writer holds it can fail on Windows where it works on Unix.
Cost: std docs, read in part: Windows `rename` uses MoveFileExW, "On Windows 10 version 1607 and above, the behavior is the same as Unix if" certain conditions hold, otherwise the target "must not be a directory" (https://doc.rust-lang.org/std/fs/fn.rename.html); `share_mode` defaults to `FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE` (https://doc.rust-lang.org/std/os/windows/fs/trait.OpenOptionsExt.html). Other programs (Node scripts, editors) may share more strictly.
Level: 1 and 3.
Avoided: keep the default share mode; write to a temp file then rename, with a short back-off retry on error 5, 32 and 33; the program only reads the journal and evidence folders.
Caught: a test with a second process holding the file open for append while Rust reads, and one that renames over an open file; the hook greps for `share_mode(`, `remove_file` and `fs::write` on paths under the journal or evidence folders.

### RFM1-15 Output edges of command-line programs: broken pipe, console encoding, exit codes
Goes wrong: `println!` panics if writing to stdout fails (the reader closed the pipe), so a hook program gives the agent a panic instead of a decision; Windows consoles may not be UTF-8; exit codes differ from what the caller expects.
Cost: std docs, read: `println!` "Panics if writing to io::stdout fails" (https://doc.rust-lang.org/std/macro.println.html). Cost to this build not measured.
Level: 3.
Avoided: `writeln!` to a locked `stdout()` with the error handled; a defined exit code from `main`; read stdin as bytes and decode; one JSON document per call, as the caller expects.
Caught: Clippy `print_stdout`, `exit` with one allowed output function; a test that closes the pipe early and checks the exit code and no panic text; a golden-output test per program against the Node script's stdout and exit code on the same inputs.

### RFM1-16 Release profile untested or unset
Goes wrong: tests run only in debug; the release profile (LTO, `panic = "abort"`, `strip`) changes behaviour (abort stops unwinding, `catch_unwind` stops working) or is never set, leaving a large binary that starts slowly.
Cost: min-sized-rust (read): `panic = "abort"` makes rustc "abort immediately rather than unwind". Performance Book (read): optimised release builds give "10-100x speedups over dev".
Level: all.
Avoided: set profiles once in the workspace manifest; run the same tests on the release build before hand-over; no `catch_unwind` for control flow.
Caught: the hook greps `[profile.release]` for the agreed keys; `cargo test --release`; the size and start-up checks above.

### RFM1-17 Compile time: long edit-build loops waste time and tokens
Goes wrong: every attempt waits for a full build; agents run `cargo build` repeatedly or `cargo clean`; compiler output fills the agent's window.
Cost: Performance Book, read: lld "has been the default [linker] on Linux since Rust 1.90. It is not yet the default on" the other platform the text names (the line was cut short in my read; check the current page for Windows); `-C link-arg=-fuse-ld=lld` selects it. The token cost of compiler output is my estimate, not measured.
Level: all.
Avoided: `cargo check` while editing, one full build at the end; no `cargo clean` without reason; commit `Cargo.lock`; `--message-format short` to cut output.
Caught: the hook counts `cargo build` and `cargo clean` calls per session and reports builds per fix; `cargo build --timings` kept; a clean-build time budget set from the first success.

### RFM1-18 `unsafe` and FFI without a recorded reason
Goes wrong: an agent reaches for `unsafe`, `transmute`, raw pointers or `static mut` to get past the borrow checker or to call a Windows API, adding undefined behaviour that no test shows.
Cost: not quantified in a source I read.
Level: all (2 where memory is shared with JavaScript; 1 for Windows APIs).
Avoided: `#![forbid(unsafe_code)]` in every crate that does not need it; any `unsafe` carries a `// SAFETY:` comment and lives in one small module; prefer a maintained crate for Windows APIs.
Caught: `#![forbid(unsafe_code)]` (compiler); Clippy `undocumented_unsafe_blocks`; the hook greps the diff for `unsafe` and requires the file to be on an approved list.

### RFM1-19 Error handling that loses the cause or turns failure into an empty result
Goes wrong: `Box<dyn Error>`, string errors, `.ok()` or `let _ =` swallow the failure; the agent reading the output sees "failed" without file, line or cause, or sees a valid-looking empty result that is wrong.
Cost: not quantified; input-processing errors are 22.4% of Rust runtime errors in the LLM study.
Level: all.
Avoided: one error enum per crate with context (path, line); log and count every skipped item; never discard a `Result` without a log event.
Caught: Clippy `let_underscore_must_use`, `let_underscore_future`, `unwrap_in_result`, `missing_errors_doc` (group not checked); a test that feeds bad input and asserts the error text contains path and line.

### RFM1-20 Per-frame performance traps in WebAssembly picture logic: clone, allocation, float width
Goes wrong: cloning vectors or strings every frame, allocating in hot loops, default hasher in hot lookups, or `f32` against JavaScript `f64`, so layout differs in the last digits or is slower than the JavaScript it replaces.
Cost: Performance Book, read (https://raw.githubusercontent.com/nnethercote/perf-book/master/src/heap-allocations.md): `clone` on a value with heap memory "typically" allocates; `Rc`/`Arc` clone does not. Our figures not measured.
Level: 2 (and 1).
Avoided: slices and indices; reuse buffers between frames; `f64` throughout; one parity test of layout output.
Caught: Clippy `redundant_clone`, `large_enum_variant`, `large_stack_arrays`; a benchmark of layout and hit-testing on the real logs with a median budget no worse than the JavaScript's (measure the JavaScript first); layout compared with the JavaScript's within an agreed tolerance.

### RFM1-21 Silent breakage from dependency updates and the lock file
Goes wrong: `cargo update`, a missing lock file or a wildcard version changes a crate between runs; a build that worked fails next day; two versions of one crate bloat the binary.
Cost: not quantified in a source I read.
Level: all.
Avoided: commit `Cargo.lock`; pin versions; build with `--locked`; update only on purpose.
Caught: `cargo build --locked` fails on lock drift; Clippy cargo-group lints `wildcard_dependencies`, `multiple_crate_versions`, `cargo_common_metadata` (enable by name); `cargo deny check bans`.

### RFM1-22 Tests that cannot fail, or that copy the code's own behaviour
Goes wrong: tests assert what the code does today, bugs included, or use values computed by the same function; a Rust version passes its own tests yet behaves differently from the one it replaces.
Cost: in the LLM study bounds and input-processing errors are the largest runtime classes, which a test written by the same model tends to share. No published rate for agent-written tests was found.
Level: all.
Avoided: expected values come from the existing JavaScript's recorded outputs on real input files, not from the new code; a test is shown to fail on a deliberately broken copy.
Caught: golden-file comparison against recorded old outputs (files the hook reads); a mutation check on changed functions (for example `cargo mutants`; I did not check it works on Windows) requiring a failing test per mutant; count of tests added per changed function.

### RFM1-23 Conditional compilation hides code from the checker
Goes wrong: code behind `#[cfg(windows)]`, a feature flag or `cfg(test)` is not compiled in the agent's run, so errors appear later, on the target or in the installer build.
Cost: not quantified.
Level: all (1 worst).
Avoided: build on Windows, the target; build every feature set that ships; avoid `cfg` where one code path will do.
Caught: `cargo check --all-targets --all-features` and `--no-default-features` in the hook; `cargo clippy --target wasm32-unknown-unknown` for level 2 crates (the target must be installed first: owner's word).

### RFM1-24 Agent edits the checks to make them pass
Goes wrong: to get past a failing check an agent adds `#![allow(...)]`, edits `clippy.toml` or the profiles, removes a test or marks it `#[ignore]`.
Cost: not quantified; no published rate found.
Level: all.
Avoided: the lint and profile files belong to the plan; a builder may not edit them.
Caught: the hook hashes the `[lints]` and `[profile]` tables, `clippy.toml`, `rust-toolchain.toml` and `deny.toml` before and after, and greps the diff for `#[allow(`, `#![allow(`, `#[ignore`; it fails if the count rises without an entry in a waiver file.

## Cannot be caught by a check (and why)

- A wrong ownership design at the start (root of RFM1-03): a script sees clone counts afterwards, not whether the data model was right; it is a plan-time decision.
- Whether a chosen crate is the right one (maintained, small, safe): the allowlist records a decision; a script cannot make it.
- Whether an `unsafe` block is correct: a hook can require comments and an approved list; correctness needs a human or a tool such as Miri (not checked whether it runs on Windows MSVC).
- Cancellation safety in general (RFM1-05): only particular tests catch particular cases.
- Real-machine effects (antivirus, other programs, editors): found only by running on the owner's machine; the hook can record them, not predict them.

## What I could not read
- Cloudflare's postmortem page (script-rendered): only a search summary and third-party write-ups.
- The PDF of arXiv 2608.00661 (the available tools cannot read a PDF from a stream, and saving is forbidden); I read the HTML version in full as text.
- Search summaries only: RustAssistant body, the crate-hallucination paper body, the Hacker News thread, the antivirus forum and issue threads, the Rust forum timing post, the blog on spawn time.
- Nothing on Sonnet or Opus writing Rust; nothing on Tauri or WebAssembly (the other helper's half).
- No source quantified dependency bloat, `unsafe`, lock drift or agent test quality; those rows rest on practice.

## My tokens
Output of tokens-self.mjs "RFM1" (before this line was added): collect: RFM1 Rust failure modes | calls 23 | tokens 1.03 M | context now 70.9 K
