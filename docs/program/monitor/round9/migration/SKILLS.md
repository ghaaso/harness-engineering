# The vetted skills for the Rust builders, and what to install

Written 2026-11-24 by helper RPLAN (analyse, Opus) from the three independent searches `skills/RSK1.md` (GitHub search
first), `skills/RSK2.md` (skill directories first) and `skills/RSK3.md` (user reports first). Commit ids and file sizes of
the recommended folders were read through the GitHub API on 2026-11-24. Nothing is installed here.

## The answer

Four sources, about 0.16 MB of text in all, read by the builders from files their briefs name:
1. **Rust in general:** Apollo GraphQL's `rust-best-practices`, trimmed to the skill page and four chapters (all builders).
2. **Rust rules for the invariant work:** an excerpt of Microsoft's Pragmatic Rust Guidelines (Opus builders, reviewers).
3. **Tauri 2:** Nevaberry's `tauri-knowledge-patch`, a list of what models get wrong in Tauri 2 (window and installer builders).
4. **Tauri 2 how-to:** three skills from `stuffbucket/skills`: commands, capabilities, Windows installer and signing.

No skill is good enough for Rust to WebAssembly or for Microsoft's build tools; builders read the official guides
named in section 3. What carries the quality is not the skills: the forum evidence (RSK3) is that agents follow rule text
unevenly, so the lints, tests and parity checks of `FAILURE-MODES.md` are the enforcer and the skills stay short.

Why short matters here: a skill read into a helper's window is re-read at every call, and the token count includes
cached reads. 50 KB of skill is about 12,500 tokens; over a 120-call builder that is about 1.5 M tokens.

## 1. Every candidate the searches found

"Found by" counts the searches that found it on their own (a copy noted by one search is not a second find).

| Candidate | Found by | What each search concluded | Verdict | Why |
|---|---|---|---|---|
| leonardomso/rust-skills | 3: RSK1, RSK2, RSK3 | RSK1 and RSK2: top pick for Rust, with changes (load only needed rules). RSK3: second choice; two open reports of wrong async rules unanswered. | Reject for this build | Its 37,825-byte index is read whole on use (about 9,500 tokens a call); two reported faults unanswered for months; the edition-2024 rules it adds over Apollo's are enforced by the compiler once `edition = "2024"` is set. The fallback if Apollo's proves thin in the trial. |
| apollographql/skills `rust-best-practices` | 1: RSK3 | Top pick, with changes: skill page plus chapters 1, 2, 4, 5; two spot checks agree with Microsoft's guidelines. | **Recommend, with changes** | Company-published and maintained, 4,405-byte skill page, chapters read on demand, no known faults; its "no unwrap outside tests" matches our lint table. Change: tell it the edition is 2024. |
| microsoft/rust-guidelines (agents/all.txt) | 2: RSK1, RSK3 | Both: with changes, cut to errors, panics, unsafe, lints, testing (about 15 KB); 136 KB too big whole. | **Recommend, with changes** | The only Microsoft-published Rust rules for agents; its "AI Guidelines" section names the parity failure (M-TAUTOLOGICAL-TESTS). Leave out M-MIMALLOC-APPS and M-TARGET-CPU (long-running-app advice; TARGET-CPU is wrong for an installer given to other PCs). |
| Jeffallan/claude-skills `rust-engineer` | 2: RSK2, RSK3 | RSK2: second choice. RSK3: reject (edition 2021, tokio-centred). | Reject | Edition 2021; built around async, while our hook programs must be synchronous (FM-14). |
| actionbook/rust-skills (= zhanghandong/rust-skills) | 3: RSK1, RSK2, RSK3 | All three: reject. | Reject | Installs hooks and a network-started server; a reported clean-up command deletes every skill in `~/.claude/skills`; no licence in the API. |
| google/rust-skills `unsafe_rust_review` | 1: RSK1 | Optional, only for a task that adds `unsafe`; 92,720 bytes. | Reject for this build | No task adds `unsafe` (FM-25 forbids it). |
| dchuk/claude-code-tauri-skills | 2: RSK1, RSK3 | RSK1: top Tauri pick, licence missing. RSK3: reject (no licence, one commit ten months old). | Reject | No licence, so no right to copy it; one commit in January against Tauri 2.12 now. |
| pedronauck/skills `tauri-v2` | 1: RSK2 (RSK3 found a copy, see next row) | Top Tauri pick, with changes; one reference file carries Tauri 1 updater keys. | Reject | Its wrong reference file is the very v1/v2 mix-up FM-18 guards against; nothing on the Windows installer options; the chosen pair covers it with 4 of 4 spot checks right. |
| nodnarbnitram/claude-code-extensions `tauri-v2` | 2: RSK2 (as a copy), RSK3 | RSK2: identical copy of pedronauck's. RSK3: reject, the author is deprecating it. | Reject | A copy; deprecated by its author. |
| Nevaberry/nevaberry-plugins `tauri-knowledge-patch` | 1: RSK3 | Recommend; 2 of 2 spot checks right against the official v2 pages; covers up to Tauri 2.5. | **Recommend, with changes** | A short list of what models get wrong in Tauri 2, which is the failure the user reports name. Change: leave out the mobile and Verso references. Tauri 2.6 to 2.12 are not covered: the compiler and FM-18 cover the rest. |
| stuffbucket/skills `tauri-*` | 1: RSK3 | With changes: an 8-skill subset (109,287 bytes); 4 of 4 spot checks right. | **Recommend, with changes** | Correct against the official pages on commands, capabilities and Windows signing. Change: three skills only (section 2), and `bun run tauri` replaced by `cargo tauri`. Few users (4 stars): the checks, not its stars, carry the weight. |
| lispking/tauri-skills | 1: RSK2 | Reject: 4 stars, no upkeep for ten months. | Reject | As found. |
| Impertio/OpenAEC Tauri-2-Claude-Skill-Package | 1: RSK3 | Reject: its README labels a correct v2 pattern as "Wrong — Tauri 1.x". | Reject | As found. |
| peditx/tauri-skills | 1: RSK1 | Reject: app-specific, no licence. | Reject | As found. |
| full-stack-skills/tauri-skills | 1: RSK1 | Reject: tiny per-plugin stubs. | Reject | As found. |
| Mindrally/skills `tauri-development` | 1: RSK1 | Not read, not rated. | Not judged | Nobody read it; not needed with the chosen pair. |
| hypothesi/mcp-server-tauri | 2: RSK2, RSK3 | Both reject: a server that drives a running app, not build guidance. | Reject | Running code to install; the behaviour checks drive the page already (`shoot.mjs`). |
| oimiragieo/agent-studio `tauri-security-rules` | 1: RSK2 | Reject: bulk-generated, 250 MB, no licence. | Reject | As found. |
| Lu1sDV/skillsmd `rust-wasm` | 2: RSK2 (could not read, 404), RSK3 | RSK3: with changes, the only Wasm skill with correct first-party sources; 2 stars; licence unclear. | Reject until it has a licence | The repository has no licence, so it may not be copied. Its list of first-party sources is the reading list of section 3. |
| pluginagentmarketplace/custom-plugin-rust `rust-wasm` | 2: RSK2, RSK3 | Both reject: thin, edition 2021, nothing on canvas or the boundary. | Reject | As found. |
| RightNow-AI/openfang `wasm-expert` | 2: RSK2, RSK3 | Both reject: WASI and components, not the browser. | Reject | Off target. |
| Other Wasm finds (openclaw `wasm-bindgen`, Yana-AI `wasm-bindgen-js-interop`, wasm-pack `AGENTS.md`, xberg `wasm-constraints`, nhan03bit `wasm`, hwclass, derushio, full-stack `tauri-app-wasm`) | 1 each: RSK1 or RSK2 | Reject or not read: placeholders, thin, project-specific, or for contributors. | Reject | As found. |
| microsoft/WinAppCli `winapp-signing`, `winapp-frameworks` | 2: RSK1, RSK2 | RSK1: reject for the default set (MSIX, not Tauri's NSIS). RSK2: with changes, only if signing or MSIX is wanted. | Reject for this build | Tauri builds NSIS here (FM-32), not MSIX; Tauri-side signing is in the chosen stuffbucket skill. Revisit only for a Store or Azure-signed copy. |
| microsoft/skills `azure-sdk-rust` | 1: RSK2 | Reject: Azure SDK crates only. | Reject | Off target. |
| NVIDIA/OpenShell `build-openshell-mxc-windows` | 1: RSK2 | Reject: that project's own build lane. | Reject | Off target. |
| CopilotKit/OpenDuet Tauri signing; C++ `msvc-cl` skills | 1: RSK1 | Found, not read. | Not judged | Not needed with the chosen set. |
| anthropics/claude-plugins-official `rust-analyzer-lsp` | 1: RSK2 | A language-server plugin, text not read. | Not judged | Not vetted; would need the rust-analyzer component. Not proposed now. |

## 2. The recommended set: exact source, size, licence, who uses it

Copied, at the commit named, with each licence file, into `docs/program/monitor/round9/migration/skills/vendor/<name>/`
with a `SOURCES.txt` (URL, commit, SHA-256 per file). They are not registered as skills: each builder's brief names the
files to read at the start of its step, which the migration hook can check, and other sessions never see them.

| Skill | Exact source | Files kept | Bytes | Licence | Used by (kind, model; level; step of PLAN.md) |
|---|---|---|---|---|---|
| `rust-best-practices` | https://github.com/apollographql/skills/tree/13ff45733a4baad1ce6e935450c93eb2655ebae4/skills/rust-best-practices (last change 2026-09-28, version 1.1.2) | `SKILL.md` 4,405; `references/chapter_01.md` 25,569 (idioms, on demand), `chapter_02.md` 5,455 (clippy, on demand), `chapter_04.md` 7,104 (errors), `chapter_05.md` 14,694 (tests) | 57,227 | MIT | Every Rust builder, Sonnet `build` and Opus `build-invariant`; levels 1 to 3; steps 1.1 to 1.5, 2.1 to 2.3, 3.1. At the start: SKILL.md and chapters 4 and 5 (26,203 bytes). |
| Microsoft Pragmatic Rust Guidelines, excerpt | https://microsoft.github.io/rust-guidelines/agents/all.txt (136,201 bytes served on 2026-11-24), repository https://github.com/microsoft/rust-guidelines at commit 9585e288d21d2da994a0550c926a09b62d79f8bd (2026-10-26) | Sections: AI Guidelines, M-APP-ERROR, M-PANIC-ON-BUG, M-UNSAFE, M-UNSOUND, M-LINT-OVERRIDE-EXPECT, M-STATIC-VERIFICATION, M-AVOID-STATICS | about 15,000 (RSK3's estimate; exact after the cut) | MIT | Opus `build-invariant` builders and the one reviewer per level (`refute`, Opus); levels 1 and 3; steps 1.3, 3.1 and each review. |
| `tauri-knowledge-patch` | https://github.com/Nevaberry/nevaberry-plugins/tree/fc4d28a859a660d76a0dc61472c3e46515dccb1d/plugins/knowledge-patch/patches-claude/tauri-knowledge-patch (last change 2026-08-27) | `SKILL.md` 11,936; `coverage.json` 1,692; references `configuration-security.md` 7,842, `core-plugins.md` 6,296, `ipc-state-tray.md` 6,659, `migration.md` 2,728, `project-distribution.md` 6,994, `windows-webviews-runtime.md` 9,393. Left out: `plugin-mobile-development.md`, `verso-runtime.md` | 53,540 | MIT | Sonnet `build` builders of the window and the installer; level 1 (and level 2 for the content policy); steps 1.4, 1.5, 2.3. |
| `tauri-commands` | https://github.com/stuffbucket/skills/tree/e1fcc2f5364f58568e5440cfadb5bb624023caca/plugins/stuffbucket/skills/tauri-commands (last change 2026-05-19) | `SKILL.md` 7,698; `templates/command.rs` 2,621; `templates/invoke.ts` 1,480 | 11,799 | MIT | Sonnet `build`; level 1; step 1.4, read only if the step adds a Tauri command (the page keeps today's HTTP calls). |
| `tauri-security-capabilities-authoring` | same repository and commit, `.../tauri-security-capabilities-authoring` | `SKILL.md` 8,660; `templates/capabilities/desktop.json` 813, `dev.json` 692, `mobile.json` 449 | 10,614 | MIT | Sonnet `build`; level 1; step 1.4. |
| `tauri-bundling-windows-signing` | same repository and commit, `.../tauri-bundling-windows-signing` | `SKILL.md` 12,570; `templates/sign-windows.ps1` 1,797; `templates/tauri.conf.windows.json` 1,648 | 16,015 | MIT | Sonnet `build`; level 1; step 1.5. |

Changes made on copying (written into each `SOURCES.txt`): Apollo's page gets one line "this workspace uses edition
2024"; stuffbucket's `bun run tauri` becomes `cargo tauri`; Microsoft's excerpt is cut by section heading, nothing
reworded. RSK3 judged 8 stuffbucket skills; the other 5 of its subset (`tauri`, `tauri-commands-error-handling`,
`tauri-events`, `tauri-events-channels-streaming`, `tauri-bundling`) are left out because level 1 keeps the page's HTTP
feed (no events or channels) and the patch covers the general bundling keys.

## 3. Areas with no skill good enough, and the guide the builders read instead

- **Rust to WebAssembly** (level 2: `wasm-bindgen`, the JavaScript boundary, canvas): no skill passed (the one with
  correct sources has no licence). Before level 2, a read helper writes a local note of about 10 KB from: the
  wasm-bindgen guide https://wasm-bindgen.github.io/wasm-bindgen/ (deploying with `--target web`, supported types,
  closures), MDN's `WebAssembly.Memory.grow` page (FM-29), the Rust and WebAssembly book's pages on implementation and code
  size (https://rustwasm.github.io/book/, archived but read by RFM2), and FM-15's rules. Step 2.0 of PLAN.md.
- **Microsoft build tools, linker, Windows SDK:** no skill found by any search. Builders do not install or repair the
  machine (FM-07); the install helper reads https://rust-lang.github.io/rustup/installation/windows-msvc.html and
  https://v2.tauri.app/start/prerequisites/ (and Microsoft's https://learn.microsoft.com/windows/dev-environment/rust/setup).
- **Fast start-up of short-lived programs** (level 3): no skill. Measured instead (FM-08, FM-26).
- **File watching, JSON lines, a small local server:** no skill. FM-10, FM-11 and FM-23 carry the rules and tests.
- **Whether Sonnet is good enough for Rust:** no search found a measurement. Settled by the trial of PLAN.md step 1.1.

## 4. Installs for his approve

Sources and download sizes are from RSK3's section 4 (server headers and release lists read 2026-11-24) and section 2
above. Installed disk sizes are given only where an official page states one. Free space on C: today: 112 GB (measured
2026-11-24). Not installed: `wasm-pack` (it fetches more tools while it runs; `wasm-bindgen` alone does the job),
`rust-docs`, `cargo-deny`, `cargo-mutants`, `cargo-nextest`.

| # | Item | Source | Download (bytes) | Disk | When |
|---|---|---|---|---|---|
| 1 | The four skill sources of section 2 | the URLs and commits in section 2 | 285,396 (Microsoft's whole file 136,201 + 149,195 of the rest) | about 164,000 kept | before level 1 |
| 2 | rustup installer 1.x | https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe | 12,839,424 | not stated | level 1 |
| 3 | Rust 1.100.0 stable, profile minimal plus clippy and rustfmt (rustc 77,945,164; cargo 9,827,408; rust-std 23,418,404; clippy 3,874,144; rustfmt 2,653,088) | rustup, from https://static.rust-lang.org/dist/channel-rust-stable.toml (channel date 2026-11-12) | 117,718,208 | not stated; measured after install | level 1 |
| 4 | Visual Studio Build Tools 2022: "MSVC v143 - VS 2022 C++ x64/x86 build tools (Latest)" and "Windows 11 SDK (10.0.22621.0)", the two parts the rustup guide names | https://aka.ms/vs/17/release/vs_BuildTools.exe | bootstrapper 4,474,072; the two parts download during install, size not on any page read (open fact F5 of PLAN.md) | Microsoft: "Requires 2.3 GB to 60 GB of available hard disk space, depending on installed features"; with only these two parts, the low end | level 1 |
| 5 | WebView2 runtime | already part of Windows 11 | 0 | shared, already there | — |
| 6 | Tauri CLI 2.12.6, prebuilt | https://github.com/tauri-apps/tauri/releases (asset `cargo-tauri-x86_64-pc-windows-msvc.zip`, tag tauri-cli-v2.12.6) | 7,939,975 | not stated | level 1 |
| 7 | NSIS, fetched by the Tauri bundler on the first installer build | Tauri's own download during `cargo tauri build` | not stated in any source read (open fact F5) | not stated | level 1, step 1.5 |
| 8 | Wasm target: rust-std for `wasm32-unknown-unknown` | `rustup target add wasm32-unknown-unknown` | 23,018,664 | not stated | level 2 |
| 9 | wasm-bindgen CLI 0.2.130 (must equal the crate version, FM-17) | https://github.com/wasm-bindgen/wasm-bindgen/releases (asset `wasm-bindgen-0.2.130-x86_64-pc-windows-msvc.tar.gz`) | 7,979,162 | not stated | level 2 |

**Total.** Known downloads: 143,257,075 bytes for level 1 (items 1 to 3 and 6, plus the 4,474,072-byte bootstrapper) and
30,997,826 bytes for level 2: **174,254,901 bytes, about 174 MB**, plus the Build Tools parts (Microsoft's figure: at least
2.3 GB of disk) and the small NSIS fetch, whose sizes are read from the installers before they run. Build output goes to
`C:/rust-work/` outside the repository; its size is measured at the first build (open fact F6; he was told several GB).
Level 3 installs nothing more.
