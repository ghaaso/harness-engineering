# l1-triage hand-back
Rows (rust-plan/l1-fix-*.json, files disjoint, none held by a running unit):
- page-walk, Opus, 10.0 M: C-001..004, C-024, FM-09.nonode, C-013, C-043 (the build's page stops answering)
- live-refresh, Sonnet, 5.2: C-029, C-042
- fences, Opus, 6.5: C-008, C-046 f (shim bypassed)
- window-net, Sonnet, 2.0: C-046 d (WebView2 to 40.99.68.34)
- relay, Opus, 3.4: C-047 (three of four calls)
- picture-oracle, Opus, 1.6: FM-base.test and .release (oracle files ignored by git)
- base-lint, Sonnet, 1.2: FM-base.fmt and .clippy (needs pv-view-3 and window-net)
- measure, Sonnet, 2.6: C-033 (needs l2-checks-3 for targets.json)

Total 24.9 M expected, 32.5 M limit.

No row:
- C-006 and C-011: today's tool drew 0 frames on one try; the build drew frames. Needs a re-run while the PC is unlocked.
- C-034: needs the after-fixture made.
- C-048, C-049: Windows Sandbox, his word.
- C-041 baseline (FM-14.load) and $.session.id (C-047): his approve:.
- FM-16.allow: coordinator adds wasm-bindgen.
- FM-02.hash: protected.sha256 never written.
- FM-05/06/07/27: hook log is in the main checkout, not the gate's copy.
- FM-02.allow, FM-03, FM-25, FM-09.grep: checks read beyond `.rs` or count file names; owner record.

The gate's copy lacked l2-glue and l2-glue-2: rows test at build's tip.
