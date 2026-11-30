# RSK1: skills for Rust builders, found from GitHub search

Read on 2026-11-24 through `gh api` and `curl` to standard output (nothing cloned, saved or run). GitHub code search
returned few hits for multi-word queries, so I used `--filename SKILL.md` / `AGENTS.md` / `CLAUDE.md` with one keyword.
The search rate limit was hit once (signing queries), so the signing area is thinner.
Sizes are the sum of all blobs in the repository tree, in bytes.

## 1. Candidates

### A. leonardomso/rust-skills (area 1: Rust in general)
- Publisher: individual (leonardomso), not official.
- Upkeep: last push 2026-06-14 ("Expand to 265 rules / 26 categories, refresh for Rust 1.96, add compile-checked CI"). No GitHub releases.
- Users: 746 stars; 9 open issues. Open reports include: "the deep-clone example costs 4-12x vs reborrow-after-await, and the Rc->Send claim fails to compile", "Fix incorrect dyn-compatibility claim for `trait-variant` in `async-fn-in-trait`", "Update rules for Rust 1.100", "Installation error in ubuntu virtual box", "Feature Request: Add Microsoft Pragmatic Rust Guidelines". Two audit PRs closed.
- Targets: SKILL.md says "Current for Rust 1.96 (2024 edition)"; has 2024-edition rules (`unsafe extern`, `#[unsafe(no_mangle)]`). Sources named: Rust API Guidelines, Performance Book, 2024 Edition Guide, Rustonomicon.
- Content: SKILL.md (37,825 B) indexes 265 one-file rules in `rules/` (about 3 KB each), 26 categories, priority ordered (ownership, errors, memory, unsafe first). The agent loads only relevant rules.
- Correctness spot check: `err-thiserror-lib` / `err-anyhow-app` (thiserror for libraries, anyhow for applications) agrees with Microsoft's M-APP-ERROR text (see B). `unsafe-extern-block` ("In Rust 2024, wrap `extern` blocks in `unsafe extern { }`") is correct for the 2024 edition. Weakness: the open issues claim wrong examples in async rules, the least relevant area here.
- Size: 1,023,282 B whole repository (includes `checks/Cargo.lock` and python checkers; the rules are far smaller). Licence: MIT.
- Verdict: RECOMMEND WITH CHANGES. Install only SKILL.md and `rules/`; treat async rules as unverified; add a line that start-up time matters for short-lived command-line programs, which the rules do not discuss.

### B. microsoft/rust-guidelines (Pragmatic Rust Guidelines) (area 1, and a little of 4)
- Publisher: Microsoft (official), "Write idiomatic Rust that scales."
- Upkeep: last push 2026-10-28. 230 stars, 37 open issues (not read). MIT.
- Agent form: one file, https://microsoft.github.io/rust-guidelines/agents/all.txt ("The entire Pragmatic Rust Guidelines in one file", src/agents/README.md). Its LFS pointer says size 136,640 B; the served file measured 136,201 B. Whole repository 190,918 B.
- Not a SKILL.md: a rule list to reference from CLAUDE.md. Covers apps (M-APP-ERROR, M-MIMALLOC-APPS, M-TARGET-CPU), FFI (M-ISOLATE-DLL-STATE), performance (M-HOTPATH, M-FAST-HASHER), safety, libraries.
- Correctness spot check: M-APP-ERROR: "Applications ... may use ohno::AppError, anyhow, eyre or similar ... you should not mix multiple application-level error types" (consistent with common practice). M-MIMALLOC-APPS: "Applications should set mimalloc as their global allocator ... up to 25% benchmark improvements"; a claim to measure, not apply blindly, for tiny start-up-sensitive programs.
- Not covered: Tauri, wasm, MSVC. 136 KB is large for always-on context; load by section.
- Verdict: RECOMMEND WITH CHANGES (cut to the apps, error, safety, performance sections).

### C. dchuk/claude-code-tauri-skills (area 2: Tauri 2; Windows packaging in area 4)
- Publisher: individual (dchuk), not official; derived from the Tauri v2 documentation.
- Upkeep: one commit, 2026-01-20 ("Add comprehensive Tauri v2 Claude Code skills", 39 skills). 36 stars, 4 open issues (add LICENSE, package as plugin, skill-score PR, add description). No release.
- Targets Tauri v2 explicitly (`src-tauri/capabilities/`, `core:window:default` permissions, "Tauri v2 frontend").
- Content: 39 SKILL.md files of about 4 to 15 KB: tauri-ipc, tauri-calling-rust, tauri-calling-frontend, tauri-frontend-events, tauri-capabilities, tauri-permissions, tauri-configuration, tauri-windows-distribution (MSI/NSIS, WebView2 modes), tauri-code-signing (Windows `certificateThumbprint`, `digestAlgorithm`), tauri-testing, tauri-sidecar, tauri-pipeline-github.
- Correctness spot check: capabilities live in `src-tauri/capabilities/`, JSON or TOML, all enabled unless `app.security.capabilities` lists some; async commands should not take `&str` (it says use owned `String`); WebView2 modes `downloadBootstrapper` (default), `embedBootstrapper`, `offlineInstaller`, `fixedVersion`, `skip`. These match my knowledge of the Tauri v2 docs. I did not re-read the official pages for a dated quote (the fetch tool only summarises), so this is checked from memory, not from the source.
- Size: 412,327 B whole repository. Licence: none stated (an open issue asks for one), so reuse rights are unclear.
- Verdict: RECOMMEND WITH CHANGES. Best available Tauri 2 package; use 8 to 10 of the 39 (ipc, calling-rust, calling-frontend, frontend-events, capabilities, permissions, configuration, windows-distribution, code-signing, testing). Needs the missing licence resolved before the owner installs it.

### D. peditx/tauri-skills (area 2)
Individual; last push 2026-07-27; 54 stars; no licence; 200,284 B. App-specific: React patterns, Python sidecar, MCP tool pattern, desktop-client session logs. REJECT.

### E. full-stack-skills/tauri-skills (area 2)
Last push 2026-10-03; 34 stars; Apache-2.0; 1,145,571 B. Many tiny per-plugin skills (about 2 KB: autostart, barcode, biometric, wasm) plus openspec boilerplate; no depth on IPC or Windows packaging. Read only the file list and sample heads. REJECT.

### F. Mindrally/skills `tauri-development` (area 2)
Individual; 314 stars for a collection that is not Tauri-specific; Apache-2.0; release v1.0.0 2026-10-08. Skill text not read. Not rated; listed so the find is not repeated.

### G. google/rust-skills `unsafe_rust_review` (area 1, unsafe only)
- Publisher: Google (org repo); last push 2026-10-28; 89 stars, 10 open issues; Apache-2.0.
- SKILL.md 92,720 B, a proof-obligation method for reviewing unsafe Rust, with EVAL.yml and test cases. README: "Developed by @joshlf working in collaboration with an AI agent", extended by @manishearth. Whole repository 13,883,789 B (evals and fixtures); an install needs only the SKILL.md.
- Relevance: narrow; these programs should avoid `unsafe`. Useful only if the wasm or Windows API work forces it.
- Verdict: RECOMMEND WITH CHANGES, optional; load only on a task that adds `unsafe`; 92 KB is too large for default context.

### H. actionbook/rust-skills (area 1)
1,613 stars; last push 2026-08-23; version 2.0.9; 22 open issues; licence not detected by GitHub (badge says MIT); 1,116,218 B. A plugin with hooks, an MCP server started by `npx -y @actionbookdev/mcp@latest`, daily-report commands and a "meta-cognition" layer framework. Open issues: "the clean-up command deletes every skill in ~/.claude/skills", "UserPromptSubmit hook fires on unrelated prompts", "rust-daily gets sent twice". REJECT: network fetches and hooks, a reported deletion of user skills, too much machinery for a Sonnet builder.

### I. Rejected, one line each
- openclaw-commons/openclaw-skill-commons `wasm-bindgen`: placeholder text (CLI options for a tool that does not exist). Reject.
- Horonomos-laps/Yana-AI `wasm-bindgen-js-interop` (5,464 B, Apache-2.0): correct basics (`#[wasm_bindgen]`, `wasm-pack build --target web`) but puts `fetch` under `js_namespace = window`, uses `.unwrap()` on `serde_wasm_bindgen::to_value`, and says nothing of canvas, `web-sys` or version. Thin. Reject.
- wasm-bindgen/wasm-pack `AGENTS.md` (official): for contributors to wasm-pack, not users. Reject for this purpose.
- hwclass/wasm-skills (2 stars), derushio/wasm-skills (1 star), full-stack-skills `tauri-app-wasm`: found by name, not read; no following.
- microsoft/winappCli `winapp-signing` (9,812 B, MIT; repo 1,391 stars, pushed 2026-11-24): official Microsoft, but for MSIX and `winapp sign`/Azure Trusted Signing, while Tauri produces NSIS or MSI. It says "`winapp cert generate` creates self-signed certificates for local testing only." Reference for Azure Trusted Signing only. Reject for the default set.
- CopilotKit/OpenDuet `Tauri-signing-SKILL.md`, and C++ `msvc-cl` skills (majiayu000/claude-skill-registry, mohitmishra786/low-level-dev-skills): found, not read.

## 2. Top pick per area
1. Rust in general: leonardomso/rust-skills (rules only), with sections of Microsoft's all.txt as a second, official opinion on application errors and safety.
2. Tauri 2: dchuk/claude-code-tauri-skills, the 8 to 10 named skills. The only package covering capabilities, IPC, events and the Windows bundler for v2. Weaknesses: one commit, no licence.
3. Rust to WebAssembly: none I would recommend (section 3).
4. Microsoft build toolchain: dchuk `tauri-windows-distribution` and `tauri-code-signing` cover the Tauri side. Nothing agent-written covers installing MSVC Build Tools or the Windows SDK.

## 3. No good skill found
- wasm-bindgen / wasm-pack / canvas drawing and the JavaScript boundary: no agent skill with users or upkeep. Fall back on the official wasm-bindgen guide (written for people).
- MSVC Build Tools, linker, Windows SDK for Rust: only C++ skills turned up. Fall back on the official Rust and Visual Studio installation pages (for people).
- Fast start-up for short-lived Rust command-line programs: none found.
- Whether Sonnet is good enough: nothing I read tests it. Two repositories have CI or EVAL files, but I found no published results by model. Not answered by this search.
- Official Tauri docs for agents: https://v2.tauri.app/llms.txt (2,798 B index) and llms-full.txt (2,908,359 B, HTTP Content-Length on 2026-11-24); the full file is too large to load whole, the index is usable.

## 5. Your tokens
collect: RSK1 Rust skills search | calls 16 | tokens 0.66 M | context now 68.4 K
