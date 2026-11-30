# RSK2: skills for Rust, Tauri 2, wasm and the Windows toolchain (read 2026-11-24)

Start: skill directories (skills.sh, claudemarketplaces, skillsmp, tessl), then the source repositories through the GitHub API and the publishers' docs. Search words were generic. Nothing was cloned, saved or run. Stars, push dates and sizes come from `gh api repos/...` on 2026-11-24. Skill text was read through `gh api ... contents ... | base64 -d`. Anthropic's skills repo (`anthropics/skills`, 199,741 stars, pushed 2026-11-16) has 19 skills; none is Rust, Tauri, wasm or Windows. `anthropics/claude-plugins-official` has only `rust-analyzer-lsp` (a language-server plugin, not guidance; text not read).

Limits: install counts were read for one skill only. I did not read every file of any package; where I read only SKILL.md I say so. The GitHub code-search API hit its rate limit, so the search for more wasm skills there was not finished (RSK1's job anyway). Reports from users beyond issue titles were not collected (RSK3's job).

## 1. Candidates

### A. leonardomso/rust-skills (area 1) - RECOMMEND WITH CHANGES
- Publisher: individual (leonardomso), not official. Last commit 2026-06-14; header says version 1.5.1 and "Current for Rust 1.96 (2024 edition)". 9 open issues, several closed refresh PRs.
- Users: 746 stars. Open issues point at real errors: "async-clone-before-await: the deep-clone example costs 4-12x vs reborrow-after-await, and the Rc->Send claim fails to compile" and "Fix incorrect dyn-compatibility claim for `trait-variant` in `async-fn-in-trait`". Another open issue asks to add Microsoft's Pragmatic Rust Guidelines.
- Content: SKILL.md 37,825 bytes plus a `rules/` folder of 265 rule files in 26 categories (ownership, errors, memory, unsafe, API, async, perf, testing, clippy, anti-patterns). CLAUDE.md and AGENTS.md are 8-byte symlinks to SKILL.md.
- Spot checks: "async fn in traits stable 1.75" is correct. "In Rust 2024, wrap extern blocks in unsafe extern" is correct (2024 edition rule). The 37 KB index is loaded whole on use, a token cost.
- Size: repository 443 KB (API size field); the rules folder was not summed. Licence MIT.
- Verdict: recommend with changes. Load only the rule files the task needs, and tell builders to trust the compiler over the two flagged async rules. Best for area 1 of what I found.
- Source: https://github.com/leonardomso/rust-skills

### B. Jeffallan/claude-skills, `rust-engineer` (area 1) - RECOMMEND WITH CHANGES (second choice)
- Publisher: individual (Jeffallan / Synergetic Solutions). Repo pushed 2026-11-23; rust-engineer last touched 2026-11-21. 12,507 stars, 15 open issues, MIT.
- Content: SKILL.md 6,187 bytes plus references async 10,697, error-handling 8,135, ownership 6,080, testing 9,800, traits 7,821: about 48.7 KB. Targets "Rust 2021 edition". Workflow ends with `cargo clippy --all-targets --all-features`, `cargo fmt --check`, `cargo test`. Loads references on demand.
- Weakness: general and tokio-centred; edition 2021; nothing on Windows, Tauri or wasm.
- Verdict: recommend with changes; a small fallback if A's size is a problem.
- Source: https://github.com/Jeffallan/claude-skills (plugin/skills/rust-engineer)

### C. pedronauck/skills, `tauri-v2` (area 2) - RECOMMEND WITH CHANGES (top pick for Tauri)
- Publisher: individual (pedronauck), not official. Skill last changed 2026-09-14; repo pushed 2026-11-21. 656 stars, 3 open issues (none about Tauri), MIT. The same package (identical 16,552-byte SKILL.md) is also in nodnarbnitram/claude-code-extensions (19 stars, last push 2026-04-20); that is a copy, not a second vote.
- Size: SKILL.md 16,552 + README 7,654 + references (capabilities 8,816; ipc-patterns 12,227; plugin 8,835; updater-distribution 4,256; advanced-runtime 5,079; index 1,889) = about 65.3 KB.
- Targets Tauri v2: `@tauri-apps/api/core` ("not `@tauri-apps/api/tauri` - that's v1 API"), `get_webview_window`, capabilities file, thin `main.rs` with `run()` in `lib.rs`, `Channel` streaming. Edition shown as 2021. Its "prevents 8+ common errors and saves ~60% tokens" table is the author's claim, not measured.
- Spot check 1, correct but stated too strongly: "Never use borrowed types (&str) in async commands". Tauri docs (https://v2.tauri.app/develop/calling-rust/, read 2026-11-24): "Currently, you cannot simply include borrowed arguments in the signature of an asynchronous function. Some common examples of types like this are &str and State<'_, Data>." The docs give a second option (return a `Result`) that the skill leaves out.
- Spot check 2, WRONG in a reference file: `references/updater-distribution-reference.md` gives `"updater": {"active": true, "endpoints": [...], "pubkey": "...", "dialog": true}`. The Tauri v2 updater page (https://v2.tauri.app/plugin/updater/, read 2026-11-24) shows `"plugins": {"updater": {"pubkey": ..., "endpoints": [...]}}` plus `"bundle": {"createUpdaterArtifacts": true}`; `active` and `dialog` do not appear on that page. So that file mixes in Tauri 1 keys and omits `createUpdaterArtifacts`.
- Windows coverage: signing keys and updater only. Nothing on the WiX or NSIS choice or the WebView2 install options (these are on https://v2.tauri.app/distribute/windows-installer/).
- Verdict: recommend with changes. Use SKILL.md plus the capabilities and ipc references; drop or fix the updater reference.
- Source: https://github.com/pedronauck/skills/tree/main/skills/curated/tauri-v2

### D. lispking/tauri-skills, `tauri-v2` (area 2) - REJECT for now
- 4 stars, last push 2026-01-28, Apache-2.0, about 45 KB (SKILL.md 2,649 bytes plus 17 rule files). Little following and no upkeep for ten months. Not read in full. C covers the same ground with more users.

### E. hypothesi/mcp-server-tauri bundled agent skills (area 2) - REJECT for this task
- 339 stars, pushed 2026-10-22, MIT. It teaches an agent to drive a running Tauri app through an MCP CLI (a testing aid, not build guidance). Judged from a search snippet only.

### F. oimiragieo/agent-studio `tauri-security-rules` (area 2) - REJECT
- 46 stars, 656 open issues, no licence, repository 250 MB: a bulk-generated collection. Not read.

### G. zhanghandong/rust-skills (same repository as actionbook/rust-skills) (area 1) - REJECT
- 1,613 stars, pushed 2026-08-23, 22 open issues, no licence (`license: null`). 38 skill folders. The m06 text is a question-asking style ("Core Question: Is this failure expected or a bug?" with "Trace Up" cross-references), not rules. It installs hooks and a dynamic-skill system. Open issues include "core-dynamic-skills: the clean-up command deletes every skill in ~/.claude/skills" and "UserPromptSubmit hook fires on unrelated prompts". Unlicensed, hook-installing, can delete skills: reject for builders.

### H. pluginagentmarketplace/custom-plugin-rust, `rust-wasm` (area 3) - REJECT (the only dedicated wasm skill I could read; weak)
- 1 star, pushed 2026-01-05, licence NOASSERTION. skills.sh (read through the fetch tool, a summary): 70 installs since 2026-01-24, three scanners pass (Gen Agent Trust Hub, Socket, Snyk). SKILL.md 8,134 bytes; whole package about 17.5 KB including a `validate.py`.
- It targets `edition = "2021"`, `wasm-bindgen = "0.2"`, `cargo install wasm-pack`, with webpack and npm-link examples. wasm-pack is not archived (github.com/rustwasm/wasm-pack, `archived=false`, pushed 2026-11-11). Current wasm-bindgen release is 0.2.130 (2026-10-30; repo wasm-bindgen/wasm-bindgen). The skill has nothing on canvas drawing, `web-sys` canvas, or the cost of crossing the JS boundary.
- Verdict: reject as a thin generic tutorial.
- Source: https://github.com/pluginagentmarketplace/custom-plugin-rust

### I. Other wasm entries (RightNow-AI/openfang `wasm-expert`, Lu1sDV `rust-wasm`, nhan03bit `wasm`, xberg-io/xberg `wasm-constraints`) - REJECT / NOT USABLE
- openfang `wasm-expert` is about WASI and the component model (listing text only). xberg `wasm-constraints` (read): a playbook for that company's own crate ("WASM target lives in `crates/xberg-wasm/`"), project-specific. The Lu1sDV and po4yka repositories returned 404 from the API, so I could not read them.

### J. microsoft/WinAppCli plugin `winapp` skills: `winapp-frameworks`, `winapp-signing`, `winapp-package` (area 4) - RECOMMEND WITH CHANGES (installers and signing only)
- Publisher: Microsoft (official). 1,391 stars, pushed 2026-11-24, release v0.8.0 on 2026-11-07 (a 0.x tool), MIT, 126 open issues, repo 50 MB.
- Read: `winapp-frameworks/SKILL.md` (11,331 bytes) has a Rust section ("Console apps are detected and launched via an execution alias") and a Tauri section ("Tauri has its own bundler for `.msi` installers ... winapp adds capabilities beyond what Tauri's built-in bundler provides (identity, sparse packages, Windows API access)"). `winapp-signing/SKILL.md` (9,812 bytes) covers `winapp cert generate`, `winapp sign` and Azure Trusted Signing; it warns the default PFX password is public and that `cert generate` certificates are for local testing only. Other sizes: package 12,568; identity 11,452; manifest 8,272; troubleshoot 12,221; setup 25,944.
- Spot check: Tauri's page (https://v2.tauri.app/distribute/windows-installer/) says installers are ".msi files using the WiX Toolset v3" or "-setup.exe files using NSIS". The skill's ".msi" line agrees but leaves out NSIS.
- Limit: these skills are about the `winapp` CLI, MSIX packaging and identity. They do not cover installing or fixing the MSVC Build Tools, linker or Windows SDK for Rust.
- Verdict: recommend with changes; take `winapp-signing` and `winapp-frameworks` only if signing or MSIX is wanted.
- Source: https://github.com/microsoft/WinAppCli (plugins/winapp/skills)

### K. microsoft/skills, `azure-sdk-rust` plugin (areas 1 and 4) - REJECT
- Microsoft, 3,243 stars, pushed 2026-11-20, MIT. Its eight Rust skills (cosmos, eventhub, identity, keyvault x3, storage blob and queue) are only for Azure SDK crates.

### L. NVIDIA/OpenShell `build-openshell-mxc-windows` (area 4) - REJECT as a skill
- From a tessl.io listing snippet only. It is for that project's own Windows MSVC build lane. Its stated rule is that "the Windows toolchain is rustup plus Visual Studio Build Tools" and the agent should not install Visual Studio, Rust, Docker or WSL itself.

## 2. Top pick per area

1. Rust in general: leonardomso/rust-skills (MIT, 265 rules, Rust 2024, kept current; load only the needed rule files). Fallback: Jeffallan `rust-engineer`, about 49 KB.
2. Tauri 2: pedronauck/skills `tauri-v2` (about 65 KB, MIT, Tauri 2 API names right in SKILL.md; fix or skip the updater reference).
3. Rust to WebAssembly: none worth recommending. Official guide for people (named, not read by me): https://wasm-bindgen.github.io/wasm-bindgen/
4. Microsoft toolchain: no skill for MSVC, linker or SDK. For installers and signing only: Microsoft's `winapp-signing` and `winapp-frameworks`. Official guide for people: https://learn.microsoft.com/windows/dev-environment/rust/setup (per a search snippet: install the C++ build tools, then `rustup default stable-msvc`; I did not read the page in full).

## 3. No good skill found for

- Rust to WebAssembly with canvas drawing and the JS boundary (area 3).
- MSVC Build Tools, linker, Windows SDK for Rust (area 4); only guides for people.
- Short-lived command-line Rust programs where start-up time matters; leonardomso's `opt-lto-release` and `opt-codegen-units` rules touch only the build side.
- Whether Sonnet is good enough: no source I read reports results by model, so I cannot say from these sources.

## 4. Your tokens

Output of `node research-tree/build/tools/tokens-self.mjs "RSK2"`, taken before this file was written:
collect: RSK2 Rust skills search | calls 13 | tokens 0.54 M | context now 61.7 K
