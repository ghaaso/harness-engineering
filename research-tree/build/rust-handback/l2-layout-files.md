# l2-layout-files hand-back

Done: files.rs (folder_of, lay_files, draw_files). Signatures unchanged; mod.rs untouched. Committed 4ed25f39 on u/l2-layout-files; ready file empty.

Tests: oracles tree, hooks, lines, cards, group, helpers, files ran; layout_files passes (16 layouts, level 3 fold:/p: nodes, anchors.file, lines in full); 4 new unit tests in files.rs pass; clippy clean for files.rs. Not shown: the oracle failing on the skeleton (code written before the first run; the skeleton returns nothing, so it could not match).

For the tracks and labels units: lay_files fills Files except `pos`, which draw_files fills (pos[id].folder is an index into folders). lout/lin hold every link to a part with a file, as draw.js does (not only drawn ones). LMAX is computed locally (track_count, 4) because tracks::tracks() is still a stub; lane = 8 + 7 x 4 when the picked file is drawn and has links. Folder sort is a binary-insertion sort (names in a folder can repeat, and the JS comparator never returns 0). cargo fmt touched logic/jump.rs and logic/mod.rs; restored. The level-3 oracle layouts do not exercise link lines (tracks stub), only the folders and files.

Hook refusals: none. Tokens about 0.6 M, 19 calls.
