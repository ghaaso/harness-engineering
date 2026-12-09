# MANIFEST: B-agents (got 2026-12-07)

Method: `curl --ssl-no-revoke`; PDFs by parallel byte ranges, size compared with Content-Length, end in %%EOF, `text.txt` from `pdftotext -layout`. Nothing installed or run.

## B10 dgm/
- paper.pdf (3,825,399 B) <- https://arxiv.org/pdf/2505.22954 (v3, 12 Mar 2026, ICLR 2026 version); text.txt (272,155 B). "Darwin Godel Machine: Open-Ended Evolution of Self-Improving Agents". Licence: arXiv default, not checked.

## B12 swe-af/
- ARCHITECTURE.md (36,677 B) <- https://raw.githubusercontent.com/Agent-Field/SWE-AF/main/docs/ARCHITECTURE.md (repository Agent-Field/SWE-AF). Repository licence: Apache-2.0 (LICENSE file head).

## B13 codeswarm-kalowery/
- README.md (16,174 B) <- https://raw.githubusercontent.com/kalowery/codeswarm/HEAD/README.md. This is the best match found: "provider-agnostic execution system for orchestrating multi-node Codex workers" (local, Slurm, AWS EC2). Licence: MIT (LICENSE file head). The name is shared: a PyPI project `codeswarm` (a terminal workspace for ACP coding agents, AGPL-3.0 per search snippet) is a different system; its page https://pypi.org/project/codeswarm/ answered with a JavaScript client challenge, so it was not kept (see below). Which one the inventory means is not settled.

## B16 cc-docs-extension/ (all from https://code.claude.com/docs/en/<path>.md, original markdown, 2026-12-07)
Not held before: features-overview.md (29,465), hooks-guide.md (67,102), plugins_overview.md (14,453), plugins_components.md (38,334), plugins_create.md (26,083), plugins_manifest-reference.md (43,839), plugins_security.md (14,904), plugins_dependencies.md (17,956), plugins_mods_overview.md (25,999), plugins_mods_create.md (25,995), plugins_mods_reference.md (24,396), plugins_mods_events.md (38,610), plugins_mods_api.md (41,782), plugins_mods_interface.md (89,466), plugins_mods_test.md (29,591). Underscore in a name = slash in the path. The hooks reference (hooks.md) was already held and is not repeated. Not taken (listed in llms.txt): plugins/mods/gallery, plugins/mods/troubleshoot, plugins/install, plugins/publish, plugins/cli-reference, plugins/marketplace-reference, plugins/create-marketplace, plugins/measure, plugin-evals. Licence line: none seen.

## B18
- speculative-actions/paper.pdf (1,472,441 B) <- https://arxiv.org/pdf/2510.04371 ; text.txt. "Speculative Actions: A Lossless Framework for Faster Agentic Systems" (Ye et al.).
- speculative-paste/paper.pdf (1,003,482 B) <- https://arxiv.org/pdf/2603.18897 ; text.txt. Title in the file: "Parallelizing Tool Execution and LLM Generation for Low-Latency Agent Serving"; the text uses the name PASTE and speculative tool calls (search snippet had given the title "Act While Thinking: Accelerating LLM Agents via Pattern-Aware Speculative Tool Execution", so the title differs between versions). Extra, taken for the "speculative tool calls" half of the item.
Licence: arXiv default, not checked.

## Needs the owner
- https://pypi.org/project/codeswarm/ : client-challenge page; not bypassed. Only needed if that is the Codeswarm meant.
