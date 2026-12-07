# Session tool: Rust or C++ for each part (decision, 2026-12-07)

Session tool-lang (analyse, Opus). His words, which outrank this file: "if any parts of this tool would be better written
in cpp than in rust we should do that, independdant session for reviewing this and deciding".

## The answer

**Every part stays in Rust.** No part would be better in C++. Every cost of the tool that was measured today comes from
how the code works, not from the language it is written in, and each one can be fixed in Rust. Moving any part would cost
tens to hundreds of millions of tokens, add a second toolchain, and break the workspace's ban on unsafe code. It would
gain nothing on his seven measures that the same fix in Rust would not gain.

The tool does have a real speed and CPU problem, measured today. The installed program uses **52 to 68 % of one CPU
core while nothing is happening**. One full read of his sessions takes **9.4 to 15.2 s** for 2.4 GB, while reading the
same bytes takes **1.4 s**. Both causes are in the design:
1. The tool polls the hook logs every 2 ms and rescans every session folder every second. It should ask the system to
   report changes instead.
2. Every read parses all 2.4 GB again into general JSON trees. It should read only the bytes added since the last read,
   and only the fields it uses.

C++ would have the same two problems unless it fixed them the same way. Fixing them is a repair round, which needs his
word and a cap. It is not done here.

## How it was decided

This was decided with Pugh concept selection, using the Rust part as the datum, and ATAM sensitivity points. The
criteria and rules were fixed in `CRITERIA.md` before any code was read. A part moves only if C++ is better on at least
one criterion and worse on none. A `+` or `-` counts only where the language itself decides the outcome (the
sensitivity point). A cost that another algorithm or build setting removes in Rust scores 0. Even a part that wins must
still pay back the switching cost, which is taken from this repository's own record of the move to Rust.

How each finding is known: **[measured]** today on this PC with nothing installed; **[record]** taken from the
repository's files; **[reasoned]** argued, not run.

## Measured today (18:15 to 18:40 UTC; installed program, process 36360, running since 13:54 UTC)

| What | Value | How |
|---|---|---|
| CPU of the tool's own process, while his sessions were writing | 68.4 % of one core (20.5 CPU-s in 30 s) | process CPU time, two samples |
| The same, with no transcript or hook log growing (0 bytes added in the 60 s before) | 52.4 % of one core | same; transcript and log sizes summed before and after |
| CPU used since it started (about 4 h 20 min) | 3,877 CPU-s; one thread alone 2,456 s | per-thread CPU times |
| Its page (WebView2, the six processes it started) | 0.1 to 4.3 % of a core each | same |
| Memory: the tool's own process / its WebView2 processes | 89 MB / about 416 MB working set | process list |
| `/data.json` (537 KB) and the page (308 KB) from its server | 0.85 to 1.06 ms per request, 5 tries | curl |
| One full read of the session files (reader.exe built 2 Dec, the same reader library) | 15.2 s, 11.7 s, 9.4 s (cold, then warmer) | three runs, about 500 KB of page data out |
| Reading the same 1,541 transcripts (2.46 GB) byte by byte | 1.4 s | cat into a byte count |
| Size of the installed program | 13.6 MB (requirement R-047: at most 94.7 MB) | file size |
| Size of the picture as Wasm | 1.62 MB, plus 37 KB of glue JavaScript | file size |
| Rust toolchain on disk | 734 MB | du |
| C++ tools present | MSVC 14.44 (installed with the Rust build tools as its linker); no CMake, clang or Emscripten | paths |

**Where the CPU goes [reasoned from the code and the thread times].** `crates/server/src/live.rs` runs:
- a tail thread that checks the metadata of each of the 14 hook logs every `TAIL_POLL_MS = 2` ms;
- a watch thread that walks every session folder to depth 4 every `WATCH_MS = 1000` ms;
- a read thread that runs the whole reader at most every 30 s once anything has changed.

The steady thread (2,456 CPU-s, 17 % of a core in a quiet 20 s sample) matches the 2 ms poll. The bursty thread
(365 CPU-s) matches the read steps. The thread names were not read, so which thread is which is inferred.

**Where the read time goes [measured, then reasoned].** Raw input takes 1.4 s and the full read takes 9.4 to 15.2 s, so
about 85 % of a read is parsing and converting. `reader/src/lines.rs` parses every line into a general
`serde_json::Value`, which allocates every string of every message, and this repeats over all 2.46 GB each time. In a
quiet minute nothing at all is appended (measured: 0 bytes in 60 s). The files are append-only logs, so reading only the
added bytes would make a steady-state read cost what was written, not 2.4 GB.

## The parts

| Part | Size | Verdict | Reason | Rests on | What would show it wrong |
|---|---|---|---|---|---|
| **Reader** (`crates/reader`): session files to facts | 15.4 K lines | **Stays in Rust** | Its cost is a full DOM parse of 2.4 GB on every read. Two fixes remove it in either language: an incremental read from saved offsets, and parsing only the fields used. The fastest parsers exist on both sides (C++ simdjson; Rust simd-json and sonic-rs, which use the same SIMD technique). With incremental reads the only full read left is at start-up, and its floor is the 1.4 s it takes to read the bytes. | measured (times above); code read; reasoned on parsers (their speeds not measured here) | A test on the same fixture where C++ with simdjson On-Demand reads the 2.4 GB into the same facts clearly faster than the best Rust form (typed serde with borrowed strings and skipped fields, or sonic-rs), **and** that gap still shows in start-up after the incremental read is built. Needs the C++ install listed below. |
| **Server** (`crates/server`): live feed, files, answers | 6.0 K lines | **Stays in Rust** | Its requests take about 1 ms. Its 52 to 68 % idle CPU comes from polling: a 2 ms poll of the logs and a 1 s scan of the folders. System change reports fix it in Rust: ReadDirectoryChangesW on Windows and FSEvents on a Mac, both wrapped by one Rust library (`notify`), which also keeps the hook-line delay check C-041 within its few milliseconds. It runs five threads that share state; Rust's compiler refuses data races between them and C++ does not. | measured (CPU, request times); code read | The idle CPU stays above a few % after polling is replaced by change reports in Rust (then something other than the design is the cause and should be looked at). |
| **Truth** (`crates/truth`): known, worked out, or not known | 0.7 K lines | **Stays in Rust** | Its job is his rule "never show unknown as fact", enforced by the type checker: no default value, no unwrap, and six compile-fail tests. C++ can come close with `std::optional` and deleted constructors, but it has no lint that forbids taking the value out unchecked across the whole program. | record (fp-F0 hand-back); reasoned | A C++ form that rejects the same six cases at compile time, plus every unchecked read, with no extra tool. |
| **Picture** (`crates/picture`): layout, hit testing, animation, built to Wasm | 31.5 K lines | **Stays in Rust** | It runs inside the page as Wasm, and C++ (Emscripten) produces the same kind of Wasm. Its frame step takes 1.0 ms median and 2.2 ms at most, with 4.2 ms frames at 240 Hz (recorded 3 Dec), so there is no speed left to win. The slow drag he saw was a CSS transition, already fixed. The memory is in WebView2 (about 416 MB), not in the picture. | record (SESSION-TOOL-NEXT-2026-12-03, measured there); measured (memory) | A frame step over about 4 ms on a level with many more boxes that Rust cannot bring down by moving less (the drag design already lays out once, at the drop). |
| **Glue** (`glue`): Wasm to page | 3.9 K lines of Rust, 0.6 K of JS | **Stays in Rust** | The border would only change name: wasm-bindgen would become embind. It goes with the picture. | reasoned | A move of the picture. |
| **Desktop shell** (`app/src-tauri`, Tauri 2) | 0.65 K lines | **Stays in Rust** | Tauri gave a Mac disk image (7.9 MB, both kinds of Mac) on the first full try, with two code changes. In C++ the shell is either the WebView2 SDK on Windows plus WKWebView on a Mac (two shells to write), or Qt WebEngine, which ships its own Chromium and would likely break the 94.7 MB size floor (not measured). Either way the same WebView would take the same memory. | record (SESSION-TOOL-NEXT, run 47092189672); reasoned | A C++ shell that builds for Windows and Mac from one source, under 94.7 MB, at no more cost than the current 0.65 K lines. |
| **Hooks** (`crates/hooks`): the harness hooks as one program (built, **not wired**: all 26 hook commands in settings still start node) | 44.0 K lines | **No difference shown; stays in Rust** | A hook's cost is starting a process: the Rust floor is 5.4 ms against 32.9 ms for node. A C++ program starts about the same way on Windows. Nothing in the language changes that number, and the work is already built. | record (A-time hand-back, RUST-TOP-STATE line 117); reasoned | A measured C++ hook process that starts materially faster than 5.4 ms on this PC. |
| **Plugin** (`plugin/`): thin launcher | 160 lines of JS | **Not a Rust or C++ question** | Plugin files are plain text by nature (R-049). It stays the launcher it is. | SRS R-049 | — |

## What the whole decision costs and gains on his seven measures

Keeping everything in Rust costs nothing new. Here is what moving parts would have cost:

- **Token count and cost.** The move from JavaScript to Rust cost **at least 590 M tokens** by 1 Dec: 472.7 M across the
  three levels to 1 Dec 02:30, plus about 90 M and 27 M for the finishing tops. The eight tops between those two points
  and the first-page rounds after them are not summed here, so the real figure is higher. That move produced about 102 K lines of Rust with their tests, so about 5.8 M tokens per thousand lines
  [record]. Using that as an order of size: the reader alone would cost on the order of 90 M, and the whole tool about
  600 M. A port from existing Rust with its tests is probably cheaper than the first build, but by how much was never
  measured. The record also shows where the 590 M went: coordinator re-reads (42 %), our own rules refusing correct work,
  and status, join and layout rules being worked out. None of it went to the language: none of the 193 hand-backs
  mentions a borrow or lifetime problem. A port to C++ would pay the coordination and checks again and gain no domain
  knowledge.
- **Hallucinations and quality.** In Rust the compiler refuses use-after-free and data races, and the protected lint table
  refuses unwrap, panic, unchecked indexing and unchecked arithmetic before any test runs. In C++ those faults are found at
  run time, if at all, unless clang-tidy and sanitizers are added and kept up. A session writing C++ therefore has less
  caught for it. [reasoned]
- **Two languages in one program.** Calling a C++ part from the Rust server needs `unsafe` FFI code. The workspace sets
  `unsafe_code = "forbid"` in the protected lint table (FM-02), so any mixed program needs his approved change to that
  table. It also needs a second build system (CMake) beside cargo, a second lint setup, and two sets of habits for the
  sessions that change the code. [measured from Cargo.toml; reasoned]
- **Time taken and throughput (building).** A full release build takes 2 to 4 minutes and an incremental server rebuild
  25 to 30 s [record: DURATIONS.md]. Comparable C++ is not measured, so no difference is shown. Disk use is high: one
  build folder was 16 GB, and 80 copies filled the disk on 1 Dec. That comes from the one-copy-per-unit scheme and debug
  settings, not the language, and build settings fix it (one shared folder, less debug data).
- **What he feels (speed, start-up, memory).** No language gain anywhere. The gains that do exist are the two design fixes
  above: idle CPU from 52 to 68 % of a core to near zero, and a read from 9 to 15 s to the size of what changed. Both are
  in Rust and both need his word.
- **Where it runs.** The Mac image already builds from the same Rust. Moving the shell to C++ would make the Mac harder.

## If he wants the one open claim tested (the reader's parse speed)

This is the only place where the language could plausibly matter, and only for start-up after the incremental read is
built. Testing it would need these installs, none of them done:
- CMake and Ninja (or the C++ CMake component of the VS Build Tools already installed);
- vcpkg with simdjson (or simdjson's two source files alone);
- the Rust crate sonic-rs in a scratch workspace (one crate download).

The test itself: a C++ prototype of the hot path, reading the frozen fixture's JSONL into the same facts, against the
best Rust form on the same files, timed as median of five runs on a quiet machine. The source and size of each install
would have to be named for his word first. A Wasm or shell test would also need the Emscripten SDK or the WebView2 SDK.
Nothing in this report calls for that.

## Not covered

- No C++ code was built or run, so every C++ figure above is reasoned or quoted from the record, never measured.
- Which thread is which was inferred from CPU times, not from thread names.
- The read was timed with the 2 Dec reader.exe, not inside the installed program. It is the same library, but it may
  differ from the installed build by later changes.
- Start-up was not measured today: the checks recorded 1,442 ms against a floor of 1,425 ms (C-043). Starting a second
  copy would have disturbed his running window.
- The built-in assistant question belongs to the other session and is not touched here.
