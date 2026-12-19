# RSK3: skills for Rust builders, found from user reports first

Helper RSK3, read 2026-11-24. Start point: where users talk about such skills (forum threads, issue trackers, blog reports), then the sources.
Package sizes are the sum of file sizes in the repository tree (GitHub API), in bytes. I read the SKILL.md text of every candidate marked "read". Nothing was cloned, saved, installed or run.

## 0. What users report (the starting point)

- **Rust users forum, "SKILLS.md for Rust development"** (https://users.rust-lang.org/t/skills-md-for-rust-development/140098, thread May 2026, read 2026-11-24). Opening post: "I've personally found that Claude's Rust output isn't very pretty and it tends to write untestable code unless it's being babysat." Reply (kornel): "I've tried supplying code style guidelines, but they get applied inconsistently. Sometimes they're completely ignored, sometimes taken too literally and make LLM uncritically rewrite existing code". Another (KSXGitHub): "Relying on the LLMs to interpret the rules correctly is often hit and miss. Sometimes, there's too much text, they'll just ignore them. So a predictable and deterministic program is much better." A positive one (Ddystopia): "after several corrections + putting stuff it consistently gets wrong in memory files it kind of learned and writes the wiring / large scale refactors ... pretty neatly". Another (ZiCog) used no skill file, only a spec plus "a requirement that cargo fmt and cargo clippy be used". Read: no one in that thread reports a measured gain from a published skill. Lesson for us: short skills plus clippy/fmt/tests as the enforcer, not long rule books.
- **Tauri 2 version confusion.** One blog (dev.to, "Why boring tech might be better for AI coding agents", found by search, only the search summary read, not the page) says v1 config fields get mixed into v2 code. A skill author's README (section 1.6 below) says the same. This is the strongest reason to load a Tauri 2 skill. I found no first-person Tauri 2 build report with Claude Code.
- **Permissions are the usual failure**: search summaries of several skill packs and a dev.to post ("Tauri sandbox permissions: why your command silently does nothing") say a custom command fails silently or is "not allowed" until a capability grants it. Not read in full.
- **Microsoft build tools**: no agent skill exists that I could find. Users report the same failure over and over on forums (link.exe not found, missing Windows SDK, LNK1181), for example https://users.rust-lang.org/t/link-exe-not-found-error-when-building-rust-on-windows-11-msvc-target/133232 (found by search, not read in full).
- **Is Sonnet good enough?** I found no Rust-specific Sonnet versus Opus measurement. Search results gave only general benchmarks of mixed model generations and one unverified comment. Evidence is therefore: not shown either way for Rust. Of the forum reports above, the complaints (untestable code, inconsistent rule following) were not model-specific. What helps any model is a compiler/test loop. Say plainly: not tested.

## 1. Candidates

### 1.1 apollographql/skills, `skills/rust-best-practices` (area 1) read
- Publisher: Apollo GraphQL (company, own engineering handbook; official for itself, not for Rust). Source handbook: https://github.com/apollographql/rust-best-practices (169 stars, pushed 2026-10-15).
- Upkeep: skills repo pushed 2026-11-18; this skill last changed 2026-09-28; version "1.1.2" in front matter.
- Users: skills repo 135 stars, 7 open issues, none about this skill (issues are a dependency dashboard, a version-increment bug closed, a caching skill request).
- Targets: front matter says "Rust 1.70+, Cargo". Stable is now 1.100.0, so edition 2024 items (unsafe extern, `#[unsafe(no_mangle)]`) are not covered. Content read: SKILL.md 4,405 bytes, nine chapter files on demand.
- Correctness spot check: (a) "Use `thiserror` for library errors, `anyhow` for binaries only" matches Microsoft's guideline M-APP-ERROR ("Applications may use Anyhow or derivatives"). (b) "`#[expect(clippy::lint)]` over `#[allow(...)]`" matches Microsoft M-LINT-OVERRIDE-EXPECT. Both agree.
- Size: 103,288 bytes (10 files, SKILL.md plus 9 references; SKILL.md tells the agent to read all relevant chapters in parallel, which can load about 100 KB in one turn, a token cost to trim). Licence: MIT.
- Not covered: Windows, Tauri, wasm, start-up time. "Never use `unwrap()`/`expect()` outside tests" is stricter than Microsoft's M-PANIC-ON-BUG, which allows panics for detected bugs.
- Verdict: **recommend with changes**: install SKILL.md only plus chapters 1, 2, 4, 5 (idioms, clippy, errors, tests); skip type-state, pointers, docs chapters to keep the window small.

### 1.2 Microsoft Pragmatic Rust Guidelines, agent file (area 1, and the only Microsoft-published Rust rule set for agents) read in part
- Publisher: Microsoft (official, https://github.com/microsoft/rust-guidelines, MIT, 230 stars, last commit 2026-10-26). Agent file: https://microsoft.github.io/rust-guidelines/agents/all.txt, read 2026-11-24, 136,201 bytes, begins "This file contains all guidelines concatenated for easy reference." Its first section is "AI Guidelines", addressed to agents' effects: "Tests do not assert ground truth (M-TAUTOLOGICAL-TESTS)", "Avoid meta design documentation", "Items are only visible through one path".
- Not a SKILL.md and not a package: a concatenated text file. 136 KB is too large to load whole.
- Users: the only user signal is an open request on leonardomso/rust-skills (issue 3, 2026-06-15) to add these guidelines to a skill, no reply. No other reports.
- Relevant headings I listed: M-APP-ERROR, M-PANIC-ON-BUG, M-UNSAFE, M-UNSOUND, M-LINT-OVERRIDE-EXPECT, M-STATIC-VERIFICATION, M-HOTPATH, M-INITIAL-CAPACITY, M-MEM-REUSE, M-FFI-TRANSLATES, M-ISOLATE-DLL-STATE, M-AVOID-STATICS, M-MIMALLOC-APPS. Caution: M-MIMALLOC-APPS and M-TARGET-CPU are performance advice for long-running apps; for a short-lived command-line program, whether they help start-up time is not shown and not tested. M-TARGET-CPU ("Applications target highest viable target-cpu") is also unsafe for an installer shipped to other PCs. I did not read these two sections' text, only their titles.
- Verdict: **recommend with changes**: cut a 15 KB excerpt (errors, panics, unsafe, lints, testing) and use it as a reference file; do not load whole.

### 1.3 leonardomso/rust-skills (area 1) read
- Publisher: individual (leonardomso), community. Licence MIT.
- Upkeep: last push 2026-06-14; version 1.5.1; no releases. Says "Current for Rust 1.96 (2024 edition)"; stable is 1.100.0 and issue 12 (2026-11-22) asks for an update. Not abandoned, five months quiet.
- Users: 746 stars, 7 open issues, 0 closed. Open issues report content faults: issue 10 (2026-11-07) says the "Good" example of `async-clone-before-await` "prescribes a deep clone where a zero-copy fix exists" and the Rc-to-Send claim fails to compile; issue 6 (2026-09-19) "Fix incorrect dyn-compatibility claim for `trait-variant`"; issue 8 proposes fixes to the first ten ownership rules. Issue 9 is an install error. The author has not answered any of them (read titles and first lines of 10, 6, 3).
- Size: 1,023,282 bytes, 285 files; SKILL.md alone 37,825 bytes. 265 rules in 26 categories. It has a `checks/` harness that compiles every rule example in CI (per issue 10's author; I did not run it). Loaded on demand per rule file, which is the right shape.
- Content for us: has unsafe, error handling, serde, testing, observability, and edition 2024 items. Nothing on Tauri, wasm, Windows, or start-up time. 37.8 KB SKILL.md index is itself large for every session.
- Verdict: **recommend with changes** as second choice: use only if the 37 KB index is trimmed to the relevant rule files. Known wrong rules in async make it riskier than 1.1. Not first pick.

### 1.4 actionbook/rust-skills (formerly zhanghandong/rust-skills) (area 1) read in part
- Publisher: individual/community. 1,613 stars, pushed 2026-08-23, 22 open issues, 242 files, 1,116,218 bytes. Licence field empty in the API.
- Users report: issue 42 (2026-10-28) "the clean-up command deletes every skill in ~/.claude/skills": the skill file line `rm -rf ~/.claude/skills/*`. Issue 39: a UserPromptSubmit hook "fires on unrelated prompts". Issue 37 and 33: skills not loading in other agents. Several issues in Chinese about adaptation.
- It is a learning and exploration kit (rust-learner, rust-daily, call-graph tools, dynamic skill generation), not a lean rule set.
- Verdict: **reject**: a destructive command and a hook in the package, large, and aims at crate exploration, not building.

### 1.5 Jeffallan/claude-skills `rust-engineer` (area 1) read
- Publisher: individual (Jeffallan, Synergetic Solutions). 12,507 stars (whole collection), pushed 2026-11-23, MIT. This skill last changed 2026-11-21. The repo has 15 open issues; none I saw about Rust (issue titles are about docs, validators, other skills).
- Content: "deep expertise in Rust 2021 edition", `thiserror`, tokio, clippy/fmt/test checks; references on ownership, traits, errors, async, testing. Package 48,720 bytes (6 files).
- Fault: targets edition 2021 where new code should use 2024; tokio-centred, but our programs are small and mostly sync. Nothing on unsafe avoidance beyond one line.
- Verdict: **reject** in favour of 1.1 (same area, newer idioms, lighter); acceptable as a fallback only.

### 1.6 Impertio/OpenAEC "Tauri-2-Claude-Skill-Package" (area 2) read in part
- Publisher: Impertio Studio (OpenAEC Foundation), 5 stars, 0 issues, created 2026-03-19, last push 2026-09-15, v1.1.1 2026-03-30, MIT. 27 skills, 138 files, 1,418,143 bytes.
- README claims the pattern `tauri::Builder::default().invoke_handler(tauri::generate_handler![greet]).run(...)` is "Wrong — Tauri 1.x pattern that fails in v2". That is false: the official page https://v2.tauri.app/develop/calling-rust/ (last updated Jun 8, 2026) uses `invoke_handler`/`generate_handler!` in v2. The real change is the lib.rs/main.rs split. A wrong headline claim in the README.
- Verdict: **reject**: unverified at 5 stars, 1.4 MB for 27 skills, and the README's own example is mis-labelled. I read only the README, not the 27 skills.

### 1.7 Nevaberry/nevaberry-plugins, `tauri-knowledge-patch` (area 2) read
- Publisher: individual/community (Nevaberry). 25 stars, 0 issues, MIT, pushed 2026-08-27, this skill's last commit 2026-08-27, `coverage.json` merged_at 2026-07-15; batches 2.0.0-migration to 2.5.0 (the current CLI is v2.12.6, 2026-11-18 per GitHub releases, so Tauri 2.6 to 2.12 are not covered).
- Content: SKILL.md 11,936 bytes with a "Breaking migration rules" section and eight references (configuration and security, IPC/state/events, windows and WebView2, distribution). It is a corrections list for what models get wrong, not a tutorial.
- Spot checks against the official docs: (a) "Each `invoke_handler(...)` call replaces the previous handler" matches https://v2.tauri.app/develop/calling-rust/ ("you cannot call invoke_handler multiple times. Only the last..."). (b) "Register `Mutex<T>`, not `Arc<Mutex<T>>`" matches https://v2.tauri.app/develop/state-management/ ("you don't need to use Arc for things stored in State because Tauri will do this for you", page last updated Oct 6, 2026). Both correct.
- Size of the Claude variant folder: 61,756 bytes (10 files). The whole repo is much larger (GitHub size field 13,451 KB), so install only this folder.
- Verdict: **recommend**: best Tauri 2 correction sheet found, small. Note it stops at 2.5.

### 1.8 stuffbucket/skills, `tauri-*` skills (area 2 and Windows installers) read in part
- Publisher: individual/community (stuffbucket), MIT, 4 stars, 19 open issues (all about the repo's MCP/router tooling, none about Tauri content), pushed 2026-11-19. Tauri skills last changed 2026-05-19 (tauri-commands). 63 Tauri `SKILL.md` files, 191 files, 795,610 bytes for all of Tauri.
- Content read: `tauri-commands` and `tauri-bundling-windows-signing` in full. Spot checks against the official docs: (a) "Commands defined in `lib.rs` cannot be `pub`" matches the official Note "Commands defined in the lib.rs file cannot be marked as pub due to a limitation in the glue code generation." (b) camelCase argument keys and `rename_all = "snake_case"` match official page. (c) The signing skill's `certificateThumbprint`, `digestAlgorithm`, `timestampUrl` and `signCommand: "relic sign --file %1 --key azure --config relic.conf"` match https://v2.tauri.app/distribute/sign/windows/. (d) "NSIS ... Windows / macOS / Linux (cross-compile); MSI (WiX v3) Windows only" matches https://v2.tauri.app/distribute/windows-installer/ ("WiX Toolset v3 ... .msi installers can only be created on Windows"). All four correct. Unchecked: the skill's size figures (~2 MB WiX runtime, ~250 KB NSIS).
- Suggested subset (about 8 skills, 114,000 bytes together by my sum of folder sizes): tauri (8,859), tauri-commands (11,799), tauri-commands-error-handling (11,692), tauri-events (12,440), tauri-events-channels-streaming (9,232), tauri-security-capabilities-authoring (10,614), tauri-bundling (28,636), tauri-bundling-windows-signing (16,015) = 109,287 bytes. The rest (sidecar, tray, mobile, SQL) is unneeded.
- Verdict: **recommend with changes**: take the subset only. Spec uses `bun run tauri`; change to the project's runner.

### 1.9 dchuk/claude-code-tauri-skills (area 2) read in part
- Publisher: individual. 36 stars, 4 open issues, no licence in API, last push 2026-01-20, 39 files, 412,327 bytes. Skills such as `distributing-tauri-for-windows` (9,951 bytes), `configuring-tauri-permissions`, `managing-tauri-plugin-permissions`.
- Verdict: **reject** as first choice: no licence, ten months old against a Tauri that is now 2.12, and stuffbucket plus Nevaberry cover the same. I did not read the text.

### 1.10 nodnarbnitram/claude-code-extensions, `tauri-v2` (area 2) read issue only
- 19 stars, last push 2026-04-20, MIT. Issue 14 (2026-05-27): "I am going to be deprecating this repo in favor of a future /skill repo. I no longer use Claude Code..."
- Verdict: **reject** (author deprecated it).

### 1.11 hypothesi/mcp-server-tauri (area 2) not a rule set
- 339 stars, 21 open issues, pushed 2026-10-22, MIT. Per its docs page it ships an MCP server plus an agent skill that drives a running Tauri app. It is a tool for driving the app, not guidance, and an MCP server means installing and running code. I did not read it beyond the search summary.
- Verdict: **reject** for this purpose (a different thing; also needs install of running code).

### 1.12 Lu1sDV/skillsmd, `rust-wasm` (area 3) read in full
- Publisher: individual (Lu1sDV), new repo, 2 stars, 0 issues, pushed 2026-11-18, no licence field for the repo; the rust-wasm folder carries `LICENSE.upstream` (MIT notice for adapted material, "Adapted from StructWeave Algorithms, Rust chapter 16").
- Upkeep: "Documentation was consulted on 2026-10-11" (its `references/sources.md`). Sources it cites are first-party: rustc target pages, https://wasm-bindgen.github.io/wasm-bindgen/ pages, the wasm-pack book at wasm-bindgen.github.io/wasm-pack. It notes "Current wasm-pack book pages explicitly label themselves unpublished".
- Content: route table (browser vs WASI), numeric-boundary rules ("JS-to-integer bindings can truncate/wrap"; `Number` versus `BigInt` for u64), closures ("Do not routinely leak closures with `forget`"), "wasm-pack --target web|bundler|nodejs chooses JS output", testing recipes, a boundary example. Half the package is WASI/component work we do not need.
- Spot checks: (a) wasm-pack's repo is now https://github.com/wasm-bindgen/wasm-pack (v0.15.1, 2026-10-30; rustwasm/wasm-pack redirects there) and the old rustwasm site says "This project and website is no longer maintained"; the skill uses the new addresses, good. (b) "Edition 2024 requires Rust 1.85 or newer": true to my knowledge; not re-checked against the edition guide.
- Size: package folder 48,382 bytes (7 files). Licence unclear for the skill's own text (repo has none in the API; adapted work MIT). Ask before use.
- Verdict: **recommend with changes**: drop `wasi-components.md` (8,334 bytes), confirm the licence. Only wasm skill found with correct modern sources.

### 1.13 pluginagentmarketplace/custom-plugin-rust `rust-wasm`, RightNow-AI/openfang `wasm-expert` (area 3) not read
- Listed on skills.sh and similar (61 and 112 installs, per search summary of third-party directories; unverified). I did not read these texts in full. `wasm-expert` is part of an agent-OS project and covers WASI/WIT, not the canvas boundary.
- Verdict: **reject** with one line each: thin or off-target and unread; 1.12 covers the area better.

## 2. Top pick per area

1. **Rust in general**: apollographql `rust-best-practices`, trimmed to four chapters (1.1), with a ~15 KB excerpt of Microsoft's agent guidelines (1.2) for panics, unsafe and errors. Reason: a company-published, maintained, lean index with on-demand chapters and no known faults; the forum evidence says short rules plus clippy and tests beat long rule books.
2. **Tauri 2**: Nevaberry `tauri-knowledge-patch` (1.7) for version corrections, plus the eight-skill stuffbucket subset (1.8) for commands, events, capabilities and installers. Reason: both pass four of four spot checks against the official v2 docs; the first fights the known v1/v2 mix-up.
3. **Rust to WebAssembly**: Lu1sDV `rust-wasm` (1.12), without the WASI file. Reason: the only one found with correct first-party sources and the JS-boundary rules we need. Low user base (2 stars): treat as unproven.
4. **Microsoft build toolchain**: no skill (section 3). The official guides below count.

## 3. What I found no good skill for

- **MSVC Build Tools, linker, Windows SDK for Rust**: no agent skill found. Official guides (for people): https://rust-lang.github.io/rustup/installation/windows-msvc.html and https://v2.tauri.app/start/prerequisites/ (Last updated Aug 20, 2026). A builder needs only a short note: the linker error means a missing "Desktop development with C++" workload or Windows SDK.
- **Signing**: covered by 1.8 (Tauri-side); no skill for signtool, Azure Trusted Signing or certificate purchase beyond that.
- **Short-lived command-line programs and start-up time**: nothing found in any skill. Only Microsoft's M-MIMALLOC-APPS / M-HOTPATH touch performance, and for long-running apps.
- **File watching, JSON-lines parsing, local servers (notify, tokio, axum)**: nothing found.
- **Canvas drawing from Rust (web-sys, CanvasRenderingContext2d)**: 1.12 only mentions web-sys and DOM text; no canvas recipe.
- **Is Sonnet good enough**: no measurement found for Rust, Tauri or wasm; not tested.

## 4. Toolchain to install

All read 2026-11-24. Sizes: download size is the file size the server reports (HTTP Content-Length, decimal MB); installed size is quoted only where an official page gives one. I could not find official installed sizes for the Rust toolchain, the Windows SDK or the Tauri CLI. Not installed or downloaded: only headers and page text were read.

| Item | Official source | Download size | Installed size | Quoted from |
|---|---|---|---|---|
| rustup (installer) | https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe (alternative from Tauri: `winget install --id Rustlang.Rustup`) | 12,839,424 bytes (12.8 MB), Last-Modified 2026-11-03 | not stated | server headers; Tauri page https://v2.tauri.app/start/prerequisites/ ("Last updated: Aug 20, 2026") |
| Rust stable, msvc target (1.100.0, channel date 2026-11-12) | rustup, from https://static.rust-lang.org/dist/channel-rust-stable.toml | rustc 77,945,164; cargo 9,827,408; rust-std 23,418,404; clippy 3,874,144; rustfmt 2,653,088; rust-docs 24,447,196 bytes (compressed .tar.xz) = 142.2 MB with docs, 117.7 MB without | not stated | manifest `version = "1.100.0 (0ef1bc386 2026-11-09)"`, `date = "2026-11-12"`; sizes from server headers |
| wasm32 target | `rustup target add wasm32-unknown-unknown` | rust-std for wasm32-unknown-unknown 23,018,664 bytes (23.0 MB) | not stated | same manifest and date |
| Microsoft C++ Build Tools, workload "Desktop development with C++" | https://aka.ms/vs/17/release/vs_BuildTools.exe (Visual Studio Build Tools 2022) | the bootstrapper is 4,474,072 bytes (4.5 MB, Last-Modified 2026-11-07); the workload itself downloads at install time, its size is not on the pages I read | "Requires 2.3 GB to 60 GB of available hard disk space, depending on installed features." | https://learn.microsoft.com/en-us/visualstudio/releases/2022/system-requirements (ms.date 2025-11-11, updated_at 2026-04-01) |
| Required components (Rust's minimum) | rustup guide: "MSVC v143 - VS 2022 C++ x64/x86 build tools (Latest)" and "Windows 11 SDK (10.0.22621.0)"; "Note that the specific version of the Windows SDK doesn't matter for pure Rust code" | not stated per component | not stated per component | https://rust-lang.github.io/rustup/installation/windows-msvc.html |
| Windows SDK | included by the workload above (listed as Recommended there: "Windows 11 SDK (10.0.26100.3916)"); standalone web installer https://go.microsoft.com/fwlink/?linkid=2196241 | the stub is 1,385,632 bytes (1.4 MB, Last-Modified 2025-02-07); which SDK version this link installs I did not confirm; the SDK payload size is not on a page I read | not stated | https://learn.microsoft.com/en-us/visualstudio/install/workload-component-id-vs-build-tools (ms.date 2025-11-11) |
| WebView2 | Windows 11: already present per Microsoft: "The Evergreen WebView2 Runtime will be included as part of the Windows 11 operating system." Tauri: "WebView 2 is already installed on Windows 10 (from version 1803 onward) and later versions of Windows." If missing: Evergreen Bootstrapper https://go.microsoft.com/fwlink/p/?LinkId=2124703 | bootstrapper 1,826,528 bytes (1.8 MB, Last-Modified 2026-11-20); Microsoft: "a tiny (approximately 2 MB) installer"; Fixed Version "over 250 MB" (not needed) | shared copy for all apps; size not stated | https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution (ms.date 2024-06-27, updated_at 2026-10-02) |
| Tauri CLI (v2.12.6, released 2026-11-18) | official page gives `cargo install tauri-cli --version "^2.0.0" --locked` (compiles from source) or `npm install --save-dev @tauri-apps/cli@latest`; prebuilt binary: https://github.com/tauri-apps/tauri/releases (tauri-cli-v2.12.6) | `cargo-tauri-x86_64-pc-windows-msvc.zip` 7,939,975 bytes (7.9 MB); a source build downloads crates and needs build disk, not measured | not stated | https://v2.tauri.app/reference/cli/ ; GitHub release asset list |
| wasm-pack (v0.15.1, 2026-10-30) | https://github.com/wasm-bindgen/wasm-pack/releases (the old rustwasm/wasm-pack redirects; rustwasm.github.io says "This project and website is no longer maintained") | `wasm-pack-v0.15.1-x86_64-pc-windows-msvc.tar.gz` 2,318,270 bytes (2.3 MB) | not stated | GitHub release asset list |
| wasm-bindgen CLI (0.2.130, 2026-10-30) | https://github.com/wasm-bindgen/wasm-bindgen/releases | `wasm-bindgen-0.2.130-x86_64-pc-windows-msvc.tar.gz` 7,979,162 bytes (8.0 MB) | not stated | GitHub release asset list |

Totals (downloads, decimal MB, my addition): rustup 12.8 + Rust stable with docs 142.2 + wasm32 23.0 + Tauri CLI 7.9 + wasm-pack 2.3 + wasm-bindgen CLI 8.0 = **196.3 MB** (171.9 MB without the rust-docs component), plus the Build Tools workload (Microsoft's range for Build Tools disk: **2.3 GB to 60 GB**; the actual workload for Rust-only use is not on a page I read). WebView2 adds nothing on Windows 11. Installed disk size of the Rust part is not officially stated; the only official disk figure is the Microsoft one.

Unchecked notes: the wasm-bindgen crate version and the wasm-bindgen CLI version must match in a project; I did not read the page that says so, so a builder must check the project's lock file. The `cargo install tauri-cli` route compiles for minutes and is the heavier choice; the prebuilt zip above is the lighter one but was not checked for a signature.

## 5. Tokens

Output of `node research-tree/build/tools/tokens-self.mjs "RSK3"`:

collect: RSK3 Rust skills search | calls 30 | tokens 2.18 M | context now 127.7 K
