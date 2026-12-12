# fp-M5b: hand-back
Cause confirmed, but most of it is outside my files. The picture never gets firstPage[].files. The glue's first_page_facts (glue/src/lib.rs about line 369) reads id, starter, status, changes and takes, but not files. parse_data's Day (line 497) has no key for them, and Day (picture/src/layout/input.rs line 19) has no field for them. So tree/mod.rs (select_opened line 241, box_roots line 763) cannot read the join, and no picture test can state one. The glue also keys facts by the last file, so the first file of a pair has no starter or status (fp-M1's two top boxes).
The repair needs three files: a Day field (input.rs), the glue passing files (parse_data, not fp-M7's state_json part), and the gathering in the tree or in boxes.rs Tree::new.
Line stopped. Nothing edited, nothing committed, no ready file. Copy C:/rust-work/units/fp-M5b is clean at build 1aa14dd3.
Tokens 1.8 M.
