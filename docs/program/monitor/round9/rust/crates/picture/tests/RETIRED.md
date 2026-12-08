# Retired parity cases of the picture's layout tests (fp-B7, PLAN.md step 7.9)

The approved design redraws parts of the picture, and no JavaScript draws its rules. His recorded rule
(TOOL-REVIEW-2026-12-01.md, "Facts"): baselines that freeze today's layout are remade when it changes. Each class below
is no longer compared with draw.js (`oracle/expected/<group>.json`, `fp-<group>.json`). Each one is judged instead by
property checks written from the SRS line that changes it (`tests/common/mod.rs`, `TreeLine` and `BlockLine`), with
expected values from the input facts or from today's drawn set, never from the Rust output. Nothing else was retired:
every other node, field and the over layer is still compared with draw.js on every layout.

| Retired class (where it was compared) | SRS line that changes it | Judged now by |
|---|---|---|
| Session cards and pills, `s:` nodes, their places, sizes, texts and fills (cards, whole) | R-001 (box cards, layers), N10/N21 in FIRST-PAGE-ORCH.md (a) (a box grows with its name), R-092 (five words) | `NameWhole`, `FiveWords`, `OneNodePerBox`, `NoOverlap` |
| Tree furniture: `tm:`, `aw:`, `op:`, `band:`, `bandt:`, `you` nodes (tree, cards, lines, whole) | R-001 (a normal tree at every level), R-009 (no rails, wrapped rows), R-028 (History is the same layered tree) | `ParentAbove`, `NoOverlap`, `NoRails` |
| The lines layer, every path in order (lines, whole, helpers, files) | R-007 as changed (lines only for started, took over, a failure, the picked file's links), R-001 (solid, dashed or none) | `StarterLines` (expected from each session's starter), `FewerLines` (R-007 (a) floor: ≤ today's count) |
| `header.rails` (tree, whole) | R-009 ("no rails") | `NoRails` |
| `header.tags` (tree, whole) | R-001 (one box per session he started, holding what came of it) | `OneNodePerBox` (today's drawn set is drawn or inside a drawn box: R-008's floor) |
| `header.waitingTags` on fp-B3's cases only (whole) | R-027 as changed (a wait only where a record shows it asked him) | `Waits` (the sessions whose status says "waits for you") |
| `bb`, `anchors.sess`, `boxes` of kind `s` (cards, hooks, whole) | R-001, R-009 (the tree's extent and the boxes' places change with its shape) | `NoOverlap`, `ParentAbove`, `StarterLines` (arrows end on the boxes) |
| Absolute places of the parts below or beside the tree (wall, helpers, files, tracks, group, `keep`, hook boxes and anchors, the over layer) | R-001, R-009 (the tree above them has another height) | Parity kept up to one move per layout (`Shift`): every relative place, text and style still equals draw.js's |
| The first page's wall and hooks, `wall`, `h:` nodes, hook anchors and boxes at level 0 (hooks, whole) | R-001 ("the hooks are one block on the first page and have their own view") | `BlockLine` (seven checks, fp-B7 part 1) |
| fp-B3's level-0 cases `fp-tree.json`, `fp-cards.json`, `fp-lines.json` | R-001, R-009, R-092: they redraw today's rules over the new facts, so they cannot judge the new layout | The checks above. `fp-whole.json` and `fp-group.json` still judge everything not retired, and give today's drawn set and line count |

The test count does not fall: `layout_tree.rs`, `layout_cards.rs` and `layout_lines.rs` each keep their unit's test,
which now runs what is left of the parity and its unit's property checks. Each also gains one test per property check.

## Retired by the hooks repair (ts-F3, tt2-0001)

| Retired class (where it was compared) | His finding that changes it | Judged now by |
|---|---|---|
| `layout_group.rs`, `group_matches_draw_js_on_every_layout`: the hook boxes, their order and captions against draw.js's fixed ten hooks (`GROUPS`) | tt2-0001 (the hooks shown with a session are the ones its own project sets up; no fixed ten boxes, a project without hooks says so) | The ten tests of `crates/reader/tests/hooks_set.rs` (five) and `crates/picture/tests/hooks_set.rs` (five): no hooks said in plain words, other names grouped by Claude Code's event, the user's hooks marked as the user's, a hook only fired in the transcript drawn as fired, another repository's hooks never drawn |
| `layout_hooks.rs` and `layout_whole.rs`: only the entries at the Hooks and Session levels (`judge_file` in `common/mod.rs` skips them); `layout_helpers.rs`: the whole test (all its draw.js entries are at the Session level, so none was left to judge; file removed) | tt2-0001: those two levels draw the hook boxes, which draw.js fixes at ten | The same ten `hooks_set.rs` tests. Every other level of `layout_hooks` and `layout_whole` is still compared with draw.js |

Nothing else was retired by this repair.
